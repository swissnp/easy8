"""Render both viewers with the same four synthetic cameras, without real sign-ins."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from unittest.mock import patch

ROOT = Path(__file__).resolve().parent
OUT = ROOT / "target" / "ui-comparison"
OUT.mkdir(parents=True, exist_ok=True)
subprocess.run(["bash", "build-preview-mac.sh"], cwd=ROOT, check=True)
subprocess.run([ROOT / "Channel One Rust Preview.app/Contents/MacOS/ChannelOnePreview",
                "--demo-shot", OUT / "rust.png"], cwd=ROOT, check=True, timeout=35)
os.environ["QT_QPA_PLATFORM"] = "offscreen"
sys.path.insert(0, str(ROOT.parent))
import viewer as ui
from PySide6.QtGui import QFont


def start(window, sid, channels):
    session = window.sessions[sid] = ui.Session(lambda _: None, None)
    session.set_channels(channels)
    session._streams_ready()
    window._on_source_transport(sid, "DIRECT")


def card(idx):
    tint = [(72, 181, 164), (87, 151, 212), (179, 142, 215), (225, 159, 96)][idx]
    n = idx // 2 + 1
    img = ui.QImage(640, 360, ui.QImage.Format_RGB32)
    img.fill(ui.QColor(*(v // 6 for v in tint)))
    p = ui.QPainter(img)
    p.setPen(ui.QColor(*(v // 4 for v in tint)))
    for x in range(0, 640, 40):
        p.drawLine(x, 0, x, 359)
    for y in range(0, 360, 40):
        p.drawLine(0, y, 639, y)
    for i in range(n):
        p.fillRect(320 + i * 40 - n * 20, 120, 30, 120, ui.QColor(*tint))
    p.fillRect(120 + n * 40, 0, 1, 360, ui.QColor(*tint))
    p.end()
    return img


app = ui.QApplication([])
with tempfile.TemporaryDirectory() as tmp, patch.object(ui, "SETTINGS_FILE", Path(tmp) / "demo.json"), \
        patch.object(ui.Window, "_start_source_session", start), patch.object(ui.Window, "_restore_sessions"):
    w = ui.Window()
    w.resize(1280, 780)
    w.show()
    w.set_grid_size(4)
    w.set_video_fill(True)
    for sid, name, count in [("east", "East Wing", 8), ("west", "West Wing", 10)]:
        w.add_source(ui.SourceSpec(sid, name, "lan", host="demo.invalid",
                                   channels=[(i, f"Channel {i:02}") for i in range(1, count + 1)]))
    for i in range(4):
        w.assign_tile(i, ("east", "west")[i % 2], i // 2 + 1, 0, auto_connect=True)
        w.tiles[i].pending_image = card(i)
        w.tiles[i].paint_pending()
    w.tree.expandAll()
    for _ in range(4):
        app.processEvents()
    assert w.grab().save(str(OUT / "qt.png"))
    w.stop_all()
    w.close()

result = ui.QImage(2608, 848, ui.QImage.Format_RGB32)
result.fill(ui.QColor("#091016"))
p = ui.QPainter(result)
p.setPen(ui.QColor("#dce8ee"))
p.setFont(QFont("Helvetica Neue", 16, QFont.Bold))
for i, (label, name) in enumerate([("Mac · Qt", "qt"), ("Rust · Windows interface on Mac", "rust")]):
    img = ui.QImage(str(OUT / f"{name}.png"))
    assert not img.isNull()
    img.setDevicePixelRatio(1)
    x = 16 + i * 1296
    p.drawText(x, 34, label)
    p.drawImage(x, 52, img.scaled(1280, 780, ui.Qt.IgnoreAspectRatio, ui.Qt.SmoothTransformation))
p.end()
assert result.save(str(OUT / "comparison.png"))
print(OUT / "comparison.png")
