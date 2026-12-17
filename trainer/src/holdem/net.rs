//! A value network at the end of the turn, as DeepStack's (Moravčík et al., 2017): given the pot and
//! both players' ranges by turn bucket, each player's value of each bucket when the rest of the
//! hand is played well. It stands in for solving the river inside a turn search
//! (`turn::solve_with_net`). The data it learns from is `value`'s; the training is in
//! `py/value_net.py`, which writes the file read here.
//!
//! The file (little-endian): `VNET0001`, the number of buckets, the stack in big blinds, the
//! number of layers, then each layer: inputs, outputs, activation (0 none, 1 PReLU), the PReLU
//! slope, the weights (outputs × inputs, by output) and the biases, all `f32` but the counts
//! (`u32`) and the activation (`u8`).
//!
//! Inputs: the pot as a share of both stacks, then player 0's range and player 1's range by
//! bucket, each adding up to 1. Outputs: player 0's values, then player 1's, as fractions of the pot
//! per unit of the opponent's weight; then, as DeepStack did, the same amount is taken off every
//! value so that the two players' range-weighted values add up to 0.

use std::fs;
use std::io;
use std::path::Path;

pub const MAGIC: &[u8; 8] = b"VNET0001";

struct Layer {
    inputs: usize,
    outputs: usize,
    prelu: Option<f32>,
    weights: Vec<f32>,
    bias: Vec<f32>,
}

pub struct ValueNet {
    pub buckets: usize,
    /// Each player's stack in big blinds, which the pot input is measured against.
    pub stack: f32,
    layers: Vec<Layer>,
}

impl ValueNet {
    pub fn load(path: &Path) -> io::Result<ValueNet> {
        let bytes = fs::read(path)?;
        let bad = |what: &str| io::Error::new(io::ErrorKind::InvalidData, format!("{}: {what}", path.display()));
        if bytes.len() < 20 || &bytes[..8] != MAGIC {
            return Err(bad("not a value network"));
        }
        let mut at = 8;
        let u32_at = |at: &mut usize| -> io::Result<u32> {
            let b = bytes.get(*at..*at + 4).ok_or_else(|| bad("too short"))?;
            *at += 4;
            Ok(u32::from_le_bytes(b.try_into().unwrap()))
        };
        let buckets = u32_at(&mut at)? as usize;
        let stack = f32::from_bits(u32_at(&mut at)?);
        let count = u32_at(&mut at)? as usize;
        let mut layers = Vec::with_capacity(count);
        for _ in 0..count {
            let inputs = u32_at(&mut at)? as usize;
            let outputs = u32_at(&mut at)? as usize;
            let activation = *bytes.get(at).ok_or_else(|| bad("too short"))?;
            at += 1;
            let slope = f32::from_bits(u32_at(&mut at)?);
            let floats = |n: usize, at: &mut usize| -> io::Result<Vec<f32>> {
                let b = bytes.get(*at..*at + 4 * n).ok_or_else(|| bad("too short"))?;
                *at += 4 * n;
                Ok(b.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect())
            };
            let weights = floats(inputs * outputs, &mut at)?;
            let bias = floats(outputs, &mut at)?;
            layers.push(Layer { inputs, outputs, prelu: (activation == 1).then_some(slope), weights, bias });
        }
        if at != bytes.len() {
            return Err(bad("unexpected bytes at the end"));
        }
        let first = layers.first().ok_or_else(|| bad("no layers"))?;
        let last = layers.last().unwrap();
        if first.inputs != 1 + 2 * buckets || last.outputs != 2 * buckets {
            return Err(bad("layer sizes do not match the buckets"));
        }
        if layers.windows(2).any(|w| w[0].outputs != w[1].inputs) {
            return Err(bad("layer sizes do not chain"));
        }
        Ok(ValueNet { buckets, stack, layers })
    }

    /// The network's raw outputs for `input`.
    pub fn forward(&self, input: &[f32]) -> Vec<f32> {
        let mut x = input.to_vec();
        for layer in &self.layers {
            let mut y = layer.bias.clone();
            for (o, out) in y.iter_mut().enumerate() {
                let row = &layer.weights[o * layer.inputs..(o + 1) * layer.inputs];
                *out += row.iter().zip(&x).map(|(w, v)| w * v).sum::<f32>();
            }
            if let Some(slope) = layer.prelu {
                y.iter_mut().for_each(|v| {
                    if *v < 0.0 {
                        *v *= slope
                    }
                });
            }
            x = y;
        }
        x
    }

    /// Each player's value of each bucket, as fractions of the pot per unit of the opponent's
    /// weight, for a pot of `pot` big blinds and ranges by bucket that each add up to 1.
    pub fn values(&self, pot: f32, ranges: [&[f32]; 2]) -> [Vec<f32>; 2] {
        let mut input = Vec::with_capacity(1 + 2 * self.buckets);
        input.push(pot / (2.0 * self.stack));
        input.extend_from_slice(ranges[0]);
        input.extend_from_slice(ranges[1]);
        let out = self.forward(&input);
        let (v0, v1) = out.split_at(self.buckets);
        let error: f32 = v0.iter().zip(ranges[0]).chain(v1.iter().zip(ranges[1])).map(|(v, r)| v * r).sum();
        let fix = |v: &[f32]| v.iter().map(|x| x - error / 2.0).collect();
        [fix(v0), fix(v1)]
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Writes a network file with these layers: (inputs, outputs, PReLU slope, weights, biases).
    pub(crate) fn write(path: &Path, buckets: usize, stack: f32, layers: &[(usize, usize, Option<f32>, Vec<f32>, Vec<f32>)]) {
        let mut b = MAGIC.to_vec();
        b.extend((buckets as u32).to_le_bytes());
        b.extend(stack.to_bits().to_le_bytes());
        b.extend((layers.len() as u32).to_le_bytes());
        for (i, o, prelu, w, bias) in layers {
            b.extend((*i as u32).to_le_bytes());
            b.extend((*o as u32).to_le_bytes());
            b.push(prelu.is_some() as u8);
            b.extend(prelu.unwrap_or(0.0).to_bits().to_le_bytes());
            w.iter().chain(bias).for_each(|x| b.extend(x.to_le_bytes()));
        }
        fs::write(path, b).unwrap();
    }

    #[test]
    fn a_written_network_computes_what_its_layers_say_and_is_zero_sum() {
        let path = std::env::temp_dir().join(format!("vnet-test-{}.bin", std::process::id()));
        // Two buckets: 5 inputs, a hidden layer of 3 with PReLU 0.5, 4 outputs.
        let w1: Vec<f32> = (0..15).map(|k| (k as f32 - 7.0) / 10.0).collect();
        let w2: Vec<f32> = (0..12).map(|k| (k as f32 - 5.0) / 8.0).collect();
        write(&path, 2, 200.0, &[(5, 3, Some(0.5), w1.clone(), vec![0.1, -0.2, 0.3]), (3, 4, None, w2.clone(), vec![0.0; 4])]);
        let net = ValueNet::load(&path).unwrap();
        fs::remove_file(&path).unwrap();
        let input = [0.25f32, 0.3, 0.7, 0.6, 0.4];
        let mut hidden = [0.1f32, -0.2, 0.3];
        for (o, h) in hidden.iter_mut().enumerate() {
            *h += (0..5).map(|i| w1[o * 5 + i] * input[i]).sum::<f32>();
            if *h < 0.0 {
                *h *= 0.5;
            }
        }
        let out: Vec<f32> = (0..4).map(|o| (0..3).map(|i| w2[o * 3 + i] * hidden[i]).sum()).collect();
        let raw = net.forward(&input);
        for (a, b) in raw.iter().zip(&out) {
            assert!((a - b).abs() < 1e-6);
        }
        let [v0, v1] = net.values(100.0, [&[0.3, 0.7], &[0.6, 0.4]]);
        let total = v0[0] * 0.3 + v0[1] * 0.7 + v1[0] * 0.6 + v1[1] * 0.4;
        assert!(total.abs() < 1e-6, "range-weighted values add up to {total}");
    }
}
