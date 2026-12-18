"""Cuts the art sheets in godot/art/sheets into sprites in godot/art/sprites.

Every sheet is 1024x1024: a 4x4 grid of 256-pixel cells on flat magenta
(the ground sheet fills its cells edge to edge). Each cell is keyed out,
trimmed to what is drawn in it and saved as a 128x128 PNG, named in SHEETS.
Run it again whenever a sheet changes:

    python3 godot/art/slice.py
"""

from pathlib import Path

import cv2
import numpy as np

HERE = Path(__file__).resolve().parent
CELL = 256
OUT = 128
# How far into each cell to start, so nothing from a neighbour bleeds in.
INSET = 4

# Each sheet's cells, row by row. None skips a cell.
SHEETS = {
    "ground": [
        "shore_turf", "wet_sand", "shallow_water", "deep_water",
        "basalt", "lava_crust", "lava", "ash",
        "cave_floor", "crystal_floor", "forest_moss", "leaf_litter",
        "marsh_mud", "still_water", "salt_flat", "steppe_grass",
    ],
    "gather": [
        "ore", "driftwood", "kelp", "tideglass",
        "pyregem", "lumincrystal", "mirrorsand", "fossil",
        "heartwood", "ore_stripped", "driftwood_stripped", "kelp_stripped",
        "iron", "planks", "rope", "sack",
    ],
    "people": [
        "tidal", "covenant", "ash", "stone",
        "lunar", "nomadic", "walk_left", "walk_right",
        "mining", "striking", "asleep", "praying",
        "spirit", "spirit_high", "body", "in_mail",
    ],
    "creatures": [
        "lurker", "sentinel", "behemoth", "bodyguard",
        "shade", "phantom", "serpent", "colossus",
        "fungal", "ash_moths", "mud_crab", "scorpion",
        "hit", "heal", "dust", "storm",
    ],
    "places": [
        "haven", "house", "ruin", "keep",
        "marker", "grave", "dug_grave", "relic",
        "board", "shrine", "forge", "pass",
        "river", "meeting_ground", "cave", "sea_cave",
    ],
    "icons": [
        "pick", "hatchet", "blade", "mail",
        "health", "ectoplasm", "outlaw", "taint",
        "rested", "asleep", "war", "alliance",
        "tide", "heat", "shield", "time",
    ],
    "items": [
        "herbs", "wheat", "berries", "mushrooms",
        "pick", "axe", "rope", "spear",
        "flask", "cauldron", "scroll", "anvil",
        "lantern", "backpack", "herb_bundle", "shield",
    ],
}

# Walk cycles, one sheet per bloodline: a row per direction (toward the
# viewer, left, right, away), four frames each. Every frame of a sheet is
# cut with the same box, feet on the same line, so the figure does not
# jump from frame to frame.
WALKS = ["tidal", "covenant", "ash", "stone", "lunar", "nomadic"]
WALK_FRAMES = [f"{way}_{frame}" for way in ("down", "left", "right", "up") for frame in range(4)]

# Sheets drawn edge to edge, with no background to key out.
FILLED = {"ground"}


def magenta(cell: np.ndarray) -> np.ndarray:
    """How magenta each pixel is: how far both red and blue rise above green."""
    b, g, r = (cell[..., i].astype(np.int32) for i in range(3))
    return np.minimum(r, b) - g


def key_out(cell: np.ndarray) -> np.ndarray:
    """The cell as BGRA with the magenta made transparent and its fringe
    cleaned. JPEG blurs the background into the edges, so the key is soft."""
    m = magenta(cell)
    alpha = np.clip((170 - m) * 255 // (170 - 70), 0, 255).astype(np.uint8)
    out = cv2.cvtColor(cell, cv2.COLOR_BGR2BGRA)
    out[..., 3] = alpha
    # Take the pink cast off the edge: pull red and blue back toward green.
    spill = np.clip(m - 25, 0, None).astype(np.int32)
    for channel in (0, 2):
        out[..., channel] = np.clip(out[..., channel].astype(np.int32) - spill, 0, 255).astype(np.uint8)
    # Specks of background JPEG left inside the cell.
    solid = (alpha > 128).astype(np.uint8)
    count, labels, stats, _ = cv2.connectedComponentsWithStats(solid, connectivity=8)
    for label in range(1, count):
        if stats[label, cv2.CC_STAT_AREA] < 60:
            out[labels == label, 3] = 0
    return out


def trim_square(sprite: np.ndarray) -> np.ndarray:
    """Trims to what is drawn, centred in a square with a little room."""
    ys, xs = np.nonzero(sprite[..., 3] > 32)
    if len(xs) == 0:
        return np.zeros((OUT, OUT, 4), np.uint8)
    top, bottom, left, right = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
    drawn = sprite[top:bottom, left:right]
    side = int(max(drawn.shape[0], drawn.shape[1]) * 1.06) + 2
    square = np.zeros((side, side, 4), np.uint8)
    y0, x0 = (side - drawn.shape[0]) // 2, (side - drawn.shape[1]) // 2
    square[y0:y0 + drawn.shape[0], x0:x0 + drawn.shape[1]] = drawn
    return cv2.resize(square, (OUT, OUT), interpolation=cv2.INTER_AREA)


def slice_walk(blood: str) -> bool:
    """Cuts one bloodline's walk sheet, if there is one, with one box for
    every frame: the smallest that holds what any frame draws."""
    path = HERE / "sheets" / f"walk_{blood}.jpg"
    if not path.exists():
        return False
    image = cv2.imread(str(path), cv2.IMREAD_COLOR)
    cells = []
    for index in range(16):
        row, col = divmod(index, 4)
        y, x = row * CELL, col * CELL
        cells.append(key_out(image[y + INSET:y + CELL - INSET, x + INSET:x + CELL - INSET]))
    drawn = np.zeros(cells[0].shape[:2], bool)
    for cell in cells:
        drawn |= cell[..., 3] > 32
    ys, xs = np.nonzero(drawn)
    top, bottom, left, right = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
    side = int(max(bottom - top, right - left) * 1.06) + 2
    out = HERE / "sprites" / f"walk_{blood}"
    out.mkdir(parents=True, exist_ok=True)
    for name, cell in zip(WALK_FRAMES, cells):
        box = cell[top:bottom, left:right]
        square = np.zeros((side, side, 4), np.uint8)
        # Centred across, feet on the bottom line.
        y0, x0 = side - box.shape[0] - 1, (side - box.shape[1]) // 2
        square[y0:y0 + box.shape[0], x0:x0 + box.shape[1]] = box
        cv2.imwrite(str(out / f"{name}.png"), cv2.resize(square, (OUT, OUT), interpolation=cv2.INTER_AREA))
    return True


def main() -> None:
    walked = [blood for blood in WALKS if slice_walk(blood)]
    print(f"walks: {', '.join(walked) or 'none'}")
    for sheet, names in SHEETS.items():
        image = cv2.imread(str(HERE / "sheets" / f"{sheet}.jpg"), cv2.IMREAD_COLOR)
        out = HERE / "sprites" / sheet
        out.mkdir(parents=True, exist_ok=True)
        for index, name in enumerate(names):
            if name is None:
                continue
            row, col = divmod(index, 4)
            y, x = row * CELL, col * CELL
            if sheet in FILLED:
                cell = image[y:y + CELL, x:x + CELL]
                sprite = cv2.resize(cell, (OUT, OUT), interpolation=cv2.INTER_AREA)
            else:
                cell = image[y + INSET:y + CELL - INSET, x + INSET:x + CELL - INSET]
                sprite = trim_square(key_out(cell))
            cv2.imwrite(str(out / f"{name}.png"), sprite)
        print(f"{sheet}: {len(names)} sprites")


if __name__ == "__main__":
    main()
