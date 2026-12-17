# Counts canonical Hold'em deals (suit permutations merged) by Burnside's lemma, for the paper's
# validation table: 169 preflop, 1,286,792 flops, 55,190,538 turns with the turn card kept apart
# (Waugh 2013, Table 1), 13,960,050 turns with the board as one set (ours). Run: python3 canonical-counts.py

import itertools
from math import comb
cards=[(r,s) for r in range(13) for s in range(4)]
def orbits(rounds):
    tot=0
    for g in itertools.permutations(range(4)):
        # induced permutation on cards; cycles
        perm={c:(c[0],g[c[1]]) for c in cards}
        seen=set(); cyc=[]
        for c in cards:
            if c in seen: continue
            l=0;x=c
            while x not in seen: seen.add(x); x=perm[x]; l+=1
            cyc.append(l)
        # count ways to choose disjoint sets of sizes rounds, each a union of cycles
        from collections import Counter
        cnt=Counter(cyc)
        # dp over cycle lengths: assign each cycle to round i or none
        lens=sorted(cnt)
        def ways(i,rem):
            if i==len(lens): return 1 if all(r==0 for r in rem) else 0
            L=lens[i]; n=cnt[L]; res=0
            # distribute k_j cycles of length L to each round j
            def rec(j,left,rem2,mult):
                nonlocal res
                if j==len(rem2):
                    res+=mult*ways(i+1,rem2); return
                for k in range(0,left+1):
                    if k*L>rem2[j]: break
                    r=list(rem2); r[j]-=k*L
                    rec(j+1,left-k,tuple(r),mult*comb(left,k))
            rec(0,n,rem,1)
            return res
        tot+=ways(0,tuple(rounds))
    return tot//24
for r in [(2,),(2,3),(2,3,1),(2,4),(2,5),(2,3,1,1)]:
    print(r,orbits(r))
