"""Trains the river value network (see src/holdem/value.rs and net.rs) on data from
`trainer river-data`, as DeepStack trained its turn network: inputs are the pot and both ranges by
bucket, outputs both players' values by bucket, a zero-sum correction last, Huber loss on the
buckets that have hands on the board.

    python3 py/value_net.py --data runs/rv-0.bin [--data more.bin ...] --out runs/river-net.bin

Writes the network in the format `ValueNet::load` reads, and prints the held-out error.
Needs numpy and torch.
"""

import argparse
import struct
import sys
import time

import numpy as np
import torch
from torch import nn

MAGIC = b"RVDATA01"
NET_MAGIC = b"VNET0001"
BIG_BLIND = 100


def load_features(paths, indices, pots):
    """Range-by-strength features from `trainer river-features`, in the order of `indices`; the
    pots must match the data's (a check that both were made from the same situations)."""
    by_index, bands = {}, None
    for path in paths:
        with open(path, "rb") as f:
            raw = f.read()
        if raw[:8] != b"RVFEAT01":
            sys.exit(f"{path}: not range features")
        (b,) = struct.unpack_from("<I", raw, 8)
        bands = b
        record = np.dtype([("index", "<u4"), ("pot", "<f4"), ("f", "<f4", (2 * b,))])
        data = np.frombuffer(raw[12:], dtype=record)
        for r in data:
            by_index[int(r["index"])] = (float(r["pot"]), r["f"])
    out = np.stack([by_index[int(i)][1] for i in indices])
    feature_pots = np.array([by_index[int(i)][0] for i in indices], dtype="f4")
    if not np.allclose(feature_pots, pots):
        sys.exit("features and data disagree on the pots: not the same situations")
    return out


def load(paths):
    """Each file's situations: pot (bb), ranges (n, 2, B), values (n, 2, B) with NaN for empty
    buckets. All files must have the same buckets and stack."""
    pots, ranges, values, indices, shape = [], [], [], [], None
    for path in paths:
        with open(path, "rb") as f:
            raw = f.read()
        if raw[:8] != MAGIC:
            sys.exit(f"{path}: not river data")
        buckets, stack = struct.unpack_from("<II", raw, 8)
        if shape and shape != (buckets, stack):
            sys.exit(f"{path}: other buckets or stack than the first file")
        shape = (buckets, stack)
        record = np.dtype([("index", "<u4"), ("pot", "<f4"), ("board", "u1", 4),
                           ("range", "<f4", (2, buckets)), ("value", "<f4", (2, buckets))])
        body = raw[16:]
        n = len(body) // record.itemsize  # a run still writing may end with part of a record
        data = np.frombuffer(body[: n * record.itemsize], dtype=record)
        indices.append(data["index"])
        pots.append(data["pot"])
        ranges.append(data["range"])
        values.append(data["value"])
    buckets, stack = shape
    return (np.concatenate(pots), np.concatenate(ranges), np.concatenate(values),
            buckets, stack / BIG_BLIND, np.concatenate(indices))


class ValueNet(nn.Module):
    def __init__(self, buckets, hidden, layers, extra=0):
        super().__init__()
        self.buckets = buckets
        sizes = [1 + 2 * buckets + extra] + [hidden] * layers
        self.hidden = nn.ModuleList(nn.Linear(a, b) for a, b in zip(sizes, sizes[1:]))
        self.prelu = nn.ModuleList(nn.PReLU(num_parameters=1, init=0.25) for _ in range(layers))
        self.out = nn.Linear(hidden, 2 * buckets)

    def forward(self, x):
        ranges = x[:, 1:1 + 2 * self.buckets]
        h = x
        for linear, act in zip(self.hidden, self.prelu):
            h = act(linear(h))
        v = self.out(h)
        # The same amount off every value, so that range-weighted values add up to 0.
        error = (v * ranges).sum(dim=1, keepdim=True)
        return v - error / 2


def export(model, buckets, stack, path):
    with open(path, "wb") as f:
        f.write(NET_MAGIC)
        f.write(struct.pack("<IfI", buckets, stack, len(model.hidden) + 1))
        layers = [(l, a) for l, a in zip(model.hidden, model.prelu)] + [(model.out, None)]
        for linear, act in layers:
            w = linear.weight.detach().cpu().numpy().astype("<f4")
            b = linear.bias.detach().cpu().numpy().astype("<f4")
            outputs, inputs = w.shape
            slope = float(act.weight.detach().cpu().item()) if act is not None else 0.0
            f.write(struct.pack("<IIBf", inputs, outputs, 1 if act is not None else 0, slope))
            f.write(w.tobytes())
            f.write(b.tobytes())


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--data", action="append", required=True)
    p.add_argument("--out", required=True)
    p.add_argument("--hidden", type=int, default=500)
    p.add_argument("--layers", type=int, default=4)
    p.add_argument("--epochs", type=int, default=200)
    p.add_argument("--batch", type=int, default=1024)
    p.add_argument("--lr", type=float, default=1e-3)
    p.add_argument("--held-out", type=float, default=0.1)
    p.add_argument("--seed", type=int, default=1)
    p.add_argument("--weight-decay", type=float, default=0.0)
    p.add_argument("--features", action="append",
                   help="range-by-strength inputs (trainer river-features); for experiments, "
                        "the Rust network cannot use them")
    args = p.parse_args()

    torch.manual_seed(args.seed)
    pots, ranges, values, buckets, stack, indices = load(args.data)
    n = len(pots)
    extra = np.zeros((n, 0), dtype="f4")
    if args.features:
        extra = load_features(args.features, indices, pots)
    present = ~np.isnan(values)
    targets = np.nan_to_num(values)
    x = np.concatenate([(pots / (2 * stack))[:, None], ranges.reshape(n, -1), extra],
                       axis=1).astype("f4")
    y = targets.reshape(n, -1).astype("f4")
    mask = present.reshape(n, -1).astype("f4")
    # A random tenth is held out to measure the error on situations never trained on.
    order = np.random.default_rng(args.seed).permutation(n)
    cut = int(n * (1 - args.held_out))
    train, test = order[:cut], order[cut:]

    device = "mps" if torch.backends.mps.is_available() else "cpu"
    t = lambda a: torch.from_numpy(a).to(device)
    X, Y, M = t(x), t(y), t(mask)
    model = ValueNet(buckets, args.hidden, args.layers, extra.shape[1]).to(device)
    opt = torch.optim.AdamW(model.parameters(), lr=args.lr, weight_decay=args.weight_decay)
    sched = torch.optim.lr_scheduler.ReduceLROnPlateau(opt, factor=0.5, patience=8)
    huber = nn.HuberLoss(reduction="none", delta=1.0)

    def loss_on(idx, train_mode):
        model.train(train_mode)
        total, weight = 0.0, 0.0
        absolute = 0.0
        for start in range(0, len(idx), args.batch):
            b = torch.from_numpy(idx[start:start + args.batch]).to(device)
            pred = model(X[b])
            l = (huber(pred, Y[b]) * M[b]).sum() / M[b].sum()
            if train_mode:
                opt.zero_grad()
                l.backward()
                opt.step()
            with torch.no_grad():
                k = M[b].sum().item()
                total += l.item() * k
                absolute += ((pred - Y[b]).abs() * M[b]).sum().item()
                weight += k
        return total / weight, absolute / weight

    print(f"{n} situations ({len(train)} to train on, {len(test)} held out), {buckets} buckets, "
          f"stack {stack:g} bb, on {device}")
    with torch.no_grad():
        mean = (Y[train] * M[train]).sum(0) / M[train].sum(0).clamp(min=1)
        base = ((mean - Y[test]).abs() * M[test]).sum().item() / M[test].sum().item()
    print(f"held-out mean absolute error of predicting each bucket's average: {base:.4f} pots")
    best, started = float("inf"), time.time()
    for epoch in range(1, args.epochs + 1):
        rng = np.random.default_rng(args.seed + epoch)
        train_loss, _ = loss_on(rng.permutation(train), True)
        with torch.no_grad():
            test_loss, test_abs = loss_on(test, False)
        sched.step(test_loss)
        if test_loss < best:
            best = test_loss
            export(model, buckets, stack, args.out)
        if epoch % 5 == 0 or epoch == 1:
            print(f"epoch {epoch}: train {train_loss:.5f}, held out {test_loss:.5f} "
                  f"(mean absolute {test_abs:.4f} pots), lr {opt.param_groups[0]['lr']:.1e}, "
                  f"{time.time() - started:.0f}s", flush=True)
        if opt.param_groups[0]["lr"] < 1e-6:
            break
    print(f"best held-out Huber loss {best:.5f}; network written to {args.out}")


if __name__ == "__main__":
    main()
