import sys
sys.path.insert(0, "tools/sverif")
import old_fp_tmp as o
import fresh_points as n
for ty in ("f64", "f32"):
    seeds, _, _ = n.references(ty)
    bad = 0
    for name, seed in seeds.items():
        if o.regime_points(name, seed) != n.regime_points(name, seed) or o.special_points(name) != n.special_points(name):
            bad += 1
            print("DIFF", name)
    print(ty, len(seeds), bad)
