# Bench kit

[Print the two-page A4 PDF](bench.pdf). Use landscape, single-sided, actual size. Verify the 50 mm scale before cutting. Do not mount this demo over an active production station.

## Reproduce the case

1. Place the upper edge away from the operator. Keep all four black registration marks visible.
2. Cut out the six cards on page two. Put them into the same row and column as on the sheet. The first row contains CAP-35, 6202-2RS and SEAL-15. The second row contains KEY-05, 6202-ZZ and RING-35.
3. Exchange only A2 and B2. Ask a second person to count the labels, then to verify the two bearing positions. The totals remain unchanged.
4. Restore the original order. Cover **the entire QR symbol** at A2 to produce a controlled unreadable case. Partial occlusion may still decode successfully because QR uses error correction.
5. The corresponding Phase 1 inputs are [corrected](../../fixtures/corrected.json), [swapped](../../fixtures/swapped.json) and [one missing read](../../fixtures/unreadable.json). These are synthetic inputs. A camera is not connected to the API yet.

## Optical specification

Coordinates use millimeters from the upper-left page corner. The mat measures 297 by 210 mm. Registration marks are 18 mm OpenCV ArUco `DICT_4X4_50` squares. Their centers, clockwise from upper left, are ID 0 (21, 21), ID 1 (276, 21), ID 2 (276, 189), ID 3 (21, 189). The six 58 by 54 mm cards sit at the intersections of x = 64.5, 148.5, 232.5 and y = 70, 140. Each QR encodes one plain SKU, with no URL or slot number.

The proposed worker maps all visible marker corners to their known physical coordinates, rejects inconsistent orientation, reprojects to a canonical plane, then decodes inside individual pocket regions. Use all 16 corners or held-out corners for residual checks. Four points alone can fit a homography exactly even when the correspondence is wrong. Reject border-crossing symbols, multiple candidates in one pocket and uncertain calibration. If global registration fails, fail the capture instead of evaluating a guessed alignment.

## Verify the asset locally

This optional check requires Poppler's `pdftoppm` on PATH and Python with OpenCV and NumPy. It is separate from the Rust build. For a Unix shell and Python 3.12, use an isolated virtual environment outside the repository.

```sh
python3 -m venv ../kitlatch-print-env
../kitlatch-print-env/bin/python -m pip install opencv-python-headless==5.1.0.95 numpy==2.3.5
../kitlatch-print-env/bin/python scripts/check_print.py
```

The check renders both pages at 96, 150 and 300 dpi. On page one it checks the IDs and marker centers within 0.5 mm. On page two it decodes each known cutout region and compares the six values with the recipe. A passing result means the **digital design** is legible to that decoder. It says nothing about camera angle, lighting, print quality, real placement accuracy or throughput.
