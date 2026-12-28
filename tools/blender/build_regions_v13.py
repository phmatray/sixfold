"""Region props for Sixfold 1.3 "Six regions", exported as .glb. One module per region (v13_<region>.py), the
shared helpers and review renders in v13_kit.py. Contract: web/world/ASSETS.md; what each prop is for and how a
map uses it: web/world/ASSETS_V13.md.

Headless only:
    blender -b --factory-startup -P tools/blender/build_regions_v13.py -- --region ember,storm \
        [--out web/world/assets] [--only kiln,ash_pine] [--sheets DIR] [--check] [--assets-extra DIR]

  --region  ember, storm, tide, dream, grove, stone, cave (the shared cave light) (comma separated) or all
  --out     export each prop to <out>/<name>.glb, a region's INTERIOR furniture to <out>/interior/<name>.glb
            (fails on > 3k triangles or > 2 MB, or a stray clip)
  --sheets  DIR/<region>_tiles.png (every prop, front and back 3/4, labelled with footprint and triangles) and
            DIR/<region>_day.png, DIR/<region>_night.png: a small map of the region built from the exported
            files like build.js builds one (cliff stacks, auto-tiled walls, ring trees), at the game camera,
            with toon lighting from the region's light block (night: the 1.3 night preset, glow parts lit)
  --night-tiles  also DIR/<region>_tiles_night.png (the tiles under the night preset, glow parts lit)
  --check   z-fighting check (check_coplanar.py) over the new props on a y = 0 ground plane
  --assets-extra  more .glb folders the sheets may borrow from (the 1.3 shared kit before it is merged)
  --textures      folder of not-yet-converted ground PNGs for the sheets (bake_ground_textures.py output)

Deterministic: every random choice is seeded per prop. It only ever writes the files its regions list.
"""
import importlib
import os
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import v13_kit as K  # noqa: E402
from v13_kit import B  # noqa: E402

REGIONS = ("ember", "storm", "tide", "dream", "grove", "stone", "cave")
SEAL = {"ember": "#e1572f", "storm": "#e2ad19", "tide": "#2f7fd0", "dream": "#8a4fc9", "grove": "#3f9a52", "stone": "#a8642f", "cave": "#5fe0c8"}


def main(argv):
    arg = lambda k: argv[argv.index(k) + 1] if k in argv else None  # noqa: E731
    regions = arg("--region") or "all"
    regions = REGIONS if regions == "all" else regions.split(",")
    out, sheets, only = arg("--out"), arg("--sheets"), arg("--only")
    only = set(only.split(",")) if only else None
    extra = [os.path.abspath(d) for d in (arg("--assets-extra") or "").split(",") if d]
    texdirs = [os.path.abspath(d) for d in (arg("--textures") or "").split(",") if d]
    out = os.path.abspath(out) if out else None
    report = []
    for region in regions:
        mod = importlib.import_module("v13_" + region)
        scn, built = K.build_set(mod, "V13_" + region, only)
        with B.use_scene(scn):
            stats = {}
            if out:
                anim = getattr(mod, "ANIM", ())
                stats = K.export_set(mod, built, out, lambda name: ["Open"] if name in anim else [])
                report += [(region, name, *s) for name, s in stats.items()]
            if "--check" in argv:
                K.check_coplanar_on_ground(scn)
            if sheets:
                sheets = os.path.abspath(sheets)
                os.makedirs(sheets, exist_ok=True)
                info = K.tile_info(mod, built, stats)
                if built:
                    K.tile_sheet(scn, mod.LIGHT, built, info, os.path.join(sheets, f"{region}_tiles.png"))
                    if "--night-tiles" in argv:
                        K.tile_sheet(scn, mod.LIGHT, built, info, os.path.join(sheets, f"{region}_tiles_night.png"), night=True)
        if sheets and getattr(mod, "VIGNETTE", None) and not only:
            vs = B.fresh_scene("V13_" + region + "_map")
            with B.use_scene(vs):
                V = dict(mod.VIGNETTE, texdirs=texdirs)
                dirs = ([out] if out else []) + [os.path.join(HERE, "..", "..", "web", "world", "assets")] + extra
                K.vignette(vs, mod.LIGHT, V, dirs, dict(mod.FOOT, **getattr(mod, "FOOT_OTHER", {})),
                           path_day=os.path.join(sheets, f"{region}_day.png"),
                           path_night=os.path.join(sheets, f"{region}_night.png"),
                           tints={"crystal_glow": SEAL[region]})
    for region, name, t, size in report:
        print(f"[v13] {region:6s} {name:18s} {t:5d} tris {size / 1024:7.1f} KB")


if __name__ == "__main__":
    main(sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else [])
