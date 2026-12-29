"""Decode the printable PDF, not a camera feed. See docs/print/README.md."""

import json
from pathlib import Path
import subprocess

import cv2 as cv
import numpy as np

ROOT = Path(__file__).resolve().parents[1]
MAT = ROOT / "docs" / "print" / "bench.pdf"
CENTERS_MM = np.array([[21, 21], [276, 21], [276, 189], [21, 189]])


def render(page, dpi):
    output = subprocess.check_output([
        "pdftoppm", "-gray", "-singlefile", "-f", str(page), "-l", str(page),
        "-r", str(dpi), str(MAT),
    ])
    pixels = cv.imdecode(np.frombuffer(output, dtype=np.uint8), cv.IMREAD_GRAYSCALE)
    if pixels is None:
        raise RuntimeError(f"Could not render page {page}")
    return pixels


def check_mat(pixels, dpi):
    dictionary = cv.aruco.getPredefinedDictionary(cv.aruco.DICT_4X4_50)
    corners, ids, _ = cv.aruco.ArucoDetector(dictionary).detectMarkers(pixels)
    if ids is None or sorted(ids.flatten().tolist()) != [0, 1, 2, 3]:
        raise AssertionError(f"Unexpected registration markers at {dpi} dpi")
    centers = np.array([points[0].mean(axis=0) for points in corners])
    centers_mm = centers[ids.flatten().argsort()] * 25.4 / dpi
    if np.max(np.abs(centers_mm - CENTERS_MM)) > 0.5:
        raise AssertionError(f"Registration marks out of position at {dpi} dpi")


def check_cards(pixels, dpi, recipe):
    decoder = cv.QRCodeDetector()
    for i, reading in enumerate(recipe):
        # Cutout sheet positions, in millimeters from the page's upper left.
        x, y = 64.5 + (i % 3) * 84, 69 + (i // 3) * 65
        bounds = (x - 29, y - 27, x + 29, y + 27)
        x1, y1, x2, y2 = [round(n * dpi / 25.4) for n in bounds]
        sku, _, _ = decoder.detectAndDecode(pixels[y1:y2, x1:x2])
        if sku != reading["sku"]:
            raise AssertionError(f"{reading['slot']} at {dpi} dpi decoded as {sku!r}")


if __name__ == "__main__":
    fixture = json.loads((ROOT / "fixtures" / "corrected.json").read_text(encoding="utf-8"))
    recipe = sorted(fixture["recipe"], key=lambda row: row["slot"])
    for dpi in (96, 150, 300):
        check_mat(render(1, dpi), dpi)
        check_cards(render(2, dpi), dpi, recipe)
        print(f"{dpi} dpi | four registration marks and six QR labels verified")
