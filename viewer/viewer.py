from __future__ import annotations

from collections import deque
from dataclasses import dataclass
from datetime import datetime
from fractions import Fraction
import hashlib
from html import escape
import json
import os
from pathlib import Path
import secrets
import subprocess as sp
import sys
import threading
import time

os.environ['PATH'] = '/opt/homebrew/bin:/usr/bin:/bin:/usr/sbin:/sbin'

import av
import p2pa
from PySide6.QtCore import QEvent, QMimeData, QIODevice, QRectF, QSaveFile, QObject, QTimer, Qt, QUrl, Signal
from PySide6.QtGui import QAction, QColor, QIcon, QDrag, QDesktopServices, QImage, QKeySequence, QPainter, QPixmap, QShortcut, QTransform
from PySide6.QtWidgets import (
    QApplication,
    QCheckBox,
    QColorDialog,
    QComboBox,
    QDialog,
    QFormLayout,
    QFrame,
    QGridLayout,
    QHBoxLayout,
    QInputDialog,
    QMessageBox,
    QLabel,
    QLineEdit,
    QMenu,
    QPushButton,
    QSizePolicy,
    QSpinBox,
    QSplitter,
    QTreeWidget,
    QTreeWidgetItem,
    QVBoxLayout,
    QWidget,
)

from easylive import CloudAccount, CloudDevice, Country, EasyLiveClient, EasyLiveError, load_countries
from session_store import SessionStore
from session import Problem, ROOT, Session, SourceSpec, Stopped

av.logging.set_level(av.logging.PANIC)

SETTINGS_FILE = ROOT / 'settings.json'
SNAPSHOT_DIR = Path.home() / 'Pictures' / 'ChannelOne'
RECORDING_DIR = Path.home() / 'Movies' / 'ChannelOne'

ROTATE_CONNECT_GRACE = 25.0  # Allow the initial P2P negotiation and relay decision.
ROTATE_FRAME_GRACE = 5.0
ROTATE_RETRY = 60.0
STANDBY_SECONDS = 12
STANDBY_LIMIT = 16
FREEZE_SECONDS = 8
AUTO_STREAM = -1  # UI only. The receiver always gets 0 (main) or 1 (sub).
MAIN_AREA = 640 * 360
SUB_AREA = 560 * 315
SOURCE_COLORS = {
    'Mint': '#65dfb4', 'Blue': '#65b5ff', 'Amber': '#ffbd57', 'Lilac': '#bd9bff',
    'Coral': '#ff8276', 'Cyan': '#45d7e8', 'Pink': '#f694ce', 'Lime': '#b5de60',
}
ROTATION_SCOPES = {
    'active': 'Active sources in grid',
    'all': 'All configured sources',
    'selected': 'Selected source',
    'custom': 'Chosen cameras',
}


def source_key(sid: str) -> str:
    # Cloud source IDs contain recorder serials. Store only an opaque lookup key.
    return hashlib.sha256(sid.encode()).hexdigest()


def color_icon(hex_color: str) -> QIcon:
    pixmap = QPixmap(14, 14)
    pixmap.fill(Qt.transparent)
    painter = QPainter(pixmap)
    painter.setRenderHint(QPainter.Antialiasing)
    painter.setPen(Qt.NoPen)
    painter.setBrush(QColor(hex_color))
    painter.drawEllipse(1, 1, 12, 12)
    painter.end()
    return QIcon(pixmap)


APP_STYLE = '''
QWidget,QDialog{background:#0f141a;color:#eff5fa;font:13px "Helvetica Neue"}
QLabel#name{font-size:19px;font-weight:700;letter-spacing:0.2px}
QLabel#state{background:#162925;color:#8ef0cc;border:1px solid #264d42;border-radius:6px;padding:4px 9px;font-size:11px;font-weight:700}
QLabel#stateRelay{background:#302515;color:#f5c573;border:1px solid #664c22;border-radius:6px;padding:4px 9px;font-size:11px;font-weight:700}
QLabel#help{color:#8fa3b5;font-size:12px}
QLabel#err{color:#f59e9e;font-size:12px}
QLabel#ok{color:#8ef0cc;font-size:12px;font-weight:600}
QPushButton,QComboBox,QLineEdit,QSpinBox{background:#1b242e;border:1px solid #2e3d4c;border-radius:7px;padding:6px 10px;color:#eff5fa}
QPushButton:hover{background:#283645}
QPushButton:checked{background:#24483f;border:1px solid #5ac8a2;color:#b8f7df}
QPushButton#go{background:#85e4c1;border:1px solid #85e4c1;color:#0a2420;font-weight:700}
QPushButton#go:hover{background:#9eedd0}
QPushButton#danger{background:#3b2226;border:1px solid #6b353c;color:#f5bcbc}
QPushButton#danger:hover{background:#4f2c32}
QPushButton#mini{padding:2px 6px;font-size:11px;border-radius:5px}
QPushButton#miniRec{background:#4f1f24;border:1px solid #c94a53;color:#ffd0d4;padding:2px 6px;font-size:11px;border-radius:5px;font-weight:700}
QPushButton:disabled,QComboBox:disabled,QLineEdit:disabled,QSpinBox:disabled{color:#667585}
QCheckBox{spacing:6px;color:#c9d8e5}
QTreeWidget{background:#121920;border:1px solid #25313d;border-radius:8px;padding:4px;outline:0}
QTreeWidget::item{padding:4px 4px;border-radius:4px}
QTreeWidget::item:selected{background:#233747;color:#ffffff}
QTreeWidget::item:hover{background:#1a2733}
QFrame#tile{background:#070a0e;border:1px solid #1c2731}
QFrame#tileSelected{background:#070a0e;border:1px solid #85e4c1}
QFrame#tileBar{background:rgba(9,17,25,215);border:none}
QLabel#recDot{background:#bc3045;color:white;font-size:10px;font-weight:bold;border-radius:4px;padding:2px 5px}
QPushButton#gridPreset{padding:5px 6px;border-radius:5px;min-width:17px}
QMenu{background:#19232d;border:1px solid #334657;padding:4px}
QMenu::item{padding:5px 16px;border-radius:4px}
QMenu::item:selected{background:#24483f}
QLabel#tileTitle{color:#f5f9fc;font-size:11px;font-weight:600;background:rgba(4,10,16,175);border-radius:4px;padding:2px 5px}
QLabel#tileMeta{color:#8699ab;font-size:11px;background:transparent}
QLabel#tileDirect{color:#85e4c1;font-size:10px;font-weight:700;background:transparent}
QLabel#tileRelay{color:#f5c573;font-size:10px;font-weight:700;background:transparent}
QLabel#tileCanvas{background:#070a0e;color:#7f93a5;font-size:13px}
QSplitter::handle{background:#1a232d;width:4px}
'''


class TileRecorder(QObject):
    """Keep disk I/O and encoding off the playback and GUI threads."""

    finished = Signal(object)
    MAX_PENDING = 16

    def __init__(self, path: Path):
        super().__init__()
        self.path = path
        self.frames_written = 0
        self.error = ''
        self._pending = deque()
        self._condition = threading.Condition()
        self._stopping = False
        self._worker = threading.Thread(target=self._run, name='MP4 writer', daemon=True)
        self._worker.start()

    def write_frame(self, frame: av.VideoFrame) -> None:
        with self._condition:
            if self._stopping:
                return
            if len(self._pending) >= self.MAX_PENDING:
                self.error = 'Encoding fell behind playback. Only the first part of the clip is available.'
                self._stopping = True
            else:
                # Timestamp on receipt. Encoder backlog must not change playback speed.
                self._pending.append((time.monotonic(), frame))
            self._condition.notify()

    def finish(self) -> None:
        with self._condition:
            self._stopping = True
            self._condition.notify()

    def close(self) -> Path:
        """Synchronous result for non-GUI callers. Tiles use finish() and the signal."""
        self.finish()
        self._worker.join()
        if self.error:
            raise Problem(self.error)
        return self.path

    def _frames(self):
        while True:
            with self._condition:
                self._condition.wait_for(lambda: self._pending or self._stopping)
                if not self._pending:
                    return
                item = self._pending.popleft()
            yield item

    def _encode(self, container, frames, first) -> None:
        start, frame = first
        width, height = frame.width & ~1, frame.height & ~1
        if width < 16 or height < 16:
            raise Problem('Invalid video frame size.')
        stream = container.add_stream('libx264', rate=25)
        codec = stream.codec_context
        codec.width, codec.height = width, height
        codec.pix_fmt = 'yuv420p'
        codec.thread_count = 2
        clock = Fraction(1, 1000)
        stream.time_base = codec.time_base = clock
        codec.options = {'preset': 'ultrafast', 'crf': '23'}
        last_pts = -1
        item = first
        while item is not None:
            received, frame = item
            yuv = frame.reformat(width=width, height=height, format='yuv420p')
            last_pts = max(last_pts + 1, round((received - start) * 1000))
            yuv.pts, yuv.time_base = last_pts, clock
            for packet in stream.encode(yuv):
                container.mux(packet)
            self.frames_written += 1
            item = next(frames, None)
        for packet in stream.encode(None):
            container.mux(packet)

    def _run(self) -> None:
        created = None
        try:
            frames = self._frames()
            first = next(frames, None)
            if first is None:
                raise Problem('No video frames received.')
            self.path.parent.mkdir(parents=True, exist_ok=True)
            # Exclusive creation guarantees a collision cannot truncate an older clip.
            with self.path.open('xb') as output:
                created = os.fstat(output.fileno())
                with av.open(output, mode='w', format='mp4') as container:
                    self._encode(container, frames, first)
            if not os.path.samestat(created, self.path.lstat()):
                raise Problem('The recording file was replaced while writing.')
            with av.open(str(self.path), mode='r') as saved:
                if (not saved.streams.video or saved.streams.video[0].frames != self.frames_written
                        or next(saved.decode(video=0), None) is None):
                    raise Problem('The finalized MP4 is missing video frames.')
        except Exception as exc:
            self.error = str(exc) or type(exc).__name__
            if created is not None:
                try:
                    if os.path.samestat(created, self.path.lstat()):
                        self.path.unlink()
                except FileNotFoundError:
                    pass
                except OSError:
                    self.error += ' Could not remove the incomplete file.'
        finally:
            with self._condition:
                self._stopping = True
                self._pending.clear()
            self.finished.emit(self)


class Decoder:
    def __init__(self):
        self.codec = None
        self.kind = None
        self.last = time.monotonic()
        self.width = 0
        self.height = 0
        self._lock = threading.Lock()
        self._recorder: TileRecorder | None = None

    def reset(self) -> None:
        with self._lock:
            self.codec = None
            self.kind = None
            self.last = time.monotonic()

    def set_recorder(self, recorder: TileRecorder | None) -> TileRecorder | None:
        with self._lock:
            prev = self._recorder
            self._recorder = recorder
            return prev

    @staticmethod
    def _detect_codec(data: bytes, fallback: int) -> int:
        if len(data) >= 3 and data[0] == 0xFF and data[1] == 0xD8 and data[2] == 0xFF:
            return 41
        limit = min(len(data), 4096)
        i = 0
        while i + 4 < limit:
            if data[i] == 0 and data[i + 1] == 0:
                if data[i + 2] == 1:
                    pos = i + 3
                elif data[i + 2] == 0 and data[i + 3] == 1:
                    pos = i + 4
                else:
                    i += 1
                    continue
                if pos + 1 < len(data):
                    b0 = data[pos]
                    b1 = data[pos + 1]
                    if (b0 & 0x81) == 0 and (b1 & 0x07) >= 1 and ((b0 >> 1) & 0x3F) in (32, 33, 34):
                        return 23
                    if (b0 & 0x80) == 0 and (b0 & 0x1F) in (7, 8):
                        return 1
                i = pos
            else:
                i += 1
        return fallback

    def decode(self, kind: int, data: bytes):
        with self._lock:
            out = []
            try:
                resolved = self._detect_codec(data, self.kind if self.kind is not None else kind)
                if self.kind != resolved:
                    self.codec = av.CodecContext.create({1: 'h264', 23: 'hevc', 41: 'mjpeg'}[resolved], 'r')
                    self.codec.thread_count = 2
                    self.kind = resolved
                frames = self.codec.decode(av.Packet(data))
                for frame in frames:
                    if frame.width > 4096 or frame.height > 4096:
                        raise Problem('Unexpected frame size.')
                    self.width = frame.width
                    self.height = frame.height
                    rgb = frame.reformat(format='rgb24')
                    if self._recorder is not None:
                        self._recorder.write_frame(frame)
                    plane = rgb.planes[0]
                    self.last = time.monotonic()
                    out.append(
                        QImage(bytes(plane), rgb.width, rgb.height, plane.line_size, QImage.Format_RGB888).copy()
                    )
            except av.error.InvalidDataError:
                pass
            if time.monotonic() - self.last > 20:
                self.codec = None
                self.kind = None
                self.last = time.monotonic()
        for img in out:
            yield img


@dataclass
class Standby:
    stream: int
    decoder: Decoder
    expires: float
    preview: tuple[float, QImage]


@dataclass
class TileAssignment:
    source_id: str
    channel: int
    stream: int = 1  # 1=Substream, 0=Mainstream


@dataclass(frozen=True)
class GridLayoutSpec:
    """Describes any rectangular (square or non-square) or asymmetric (featured + surround) grid."""

    key: str
    label: str
    rows: int
    cols: int
    cells: tuple[tuple[int, int, int, int], ...]  # (row, col, row_span, col_span)

    @property
    def count(self) -> int:
        return len(self.cells)


def make_rect_layout(cols: int, rows: int, key: str | None = None, label: str | None = None) -> GridLayoutSpec:
    c = max(1, min(8, int(cols)))
    r = max(1, min(8, int(rows)))
    cells = tuple((ri, ci, 1, 1) for ri in range(r) for ci in range(c))
    k = key or f'{c}x{r}'
    lbl = label or f'{c}×{r} ({c * r})'
    return GridLayoutSpec(k, lbl, r, c, cells)


GRID_PRESETS: dict[str, GridLayoutSpec] = {
    '1x1': make_rect_layout(1, 1, '1x1', '1×1 (1)'),
    '2x1': make_rect_layout(2, 1, '2x1', '2×1 (2 side-by-side)'),
    '2x2': make_rect_layout(2, 2, '2x2', '2×2 (4)'),
    '3x2': make_rect_layout(3, 2, '3x2', '3×2 (6 grid)'),
    '1+5': GridLayoutSpec(
        '1+5',
        '1+5 (6 featured)',
        3,
        3,
        (
            (0, 0, 2, 2),
            (0, 2, 1, 1),
            (1, 2, 1, 1),
            (2, 0, 1, 1),
            (2, 1, 1, 1),
            (2, 2, 1, 1),
        ),
    ),
    '4x2': make_rect_layout(4, 2, '4x2', '4×2 (8 grid)'),
    '1+7': GridLayoutSpec(
        '1+7',
        '1+7 (8 featured)',
        4,
        4,
        (
            (0, 0, 3, 3),
            (0, 3, 1, 1),
            (1, 3, 1, 1),
            (2, 3, 1, 1),
            (3, 0, 1, 1),
            (3, 1, 1, 1),
            (3, 2, 1, 1),
            (3, 3, 1, 1),
        ),
    ),
    '3x3': make_rect_layout(3, 3, '3x3', '3×3 (9)'),
    '4x3': make_rect_layout(4, 3, '4x3', '4×3 (12 widescreen)'),
    '3x4': make_rect_layout(3, 4, '3x4', '3×4 (12 tall)'),
    '1+11': GridLayoutSpec(
        '1+11',
        '1+11 (12 featured)',
        3,
        5,
        (
            (0, 0, 2, 2),
            (0, 2, 1, 1),
            (0, 3, 1, 1),
            (0, 4, 1, 1),
            (1, 2, 1, 1),
            (1, 3, 1, 1),
            (1, 4, 1, 1),
            (2, 0, 1, 1),
            (2, 1, 1, 1),
            (2, 2, 1, 1),
            (2, 3, 1, 1),
            (2, 4, 1, 1),
        ),
    ),
    '1+12': GridLayoutSpec(
        '1+12',
        '1+12 (13 featured)',
        4,
        4,
        (
            (0, 0, 2, 2),
            (0, 2, 1, 1),
            (0, 3, 1, 1),
            (1, 2, 1, 1),
            (1, 3, 1, 1),
            (2, 0, 1, 1),
            (2, 1, 1, 1),
            (2, 2, 1, 1),
            (2, 3, 1, 1),
            (3, 0, 1, 1),
            (3, 1, 1, 1),
            (3, 2, 1, 1),
            (3, 3, 1, 1),
        ),
    ),
    '4x4': make_rect_layout(4, 4, '4x4', '4×4 (16)'),
    '5x4': make_rect_layout(5, 4, '5x4', '5×4 (20)'),
    '5x5': make_rect_layout(5, 5, '5x5', '5×5 (25)'),
}

DEFAULT_COUNT_TO_LAYOUT: dict[int, str] = {
    1: '1x1',
    2: '2x1',
    4: '2x2',
    6: '1+5',
    8: '1+7',
    9: '3x3',
    12: '4x3',
    13: '1+12',
    16: '4x4',
    20: '5x4',
    25: '5x5',
}


def resolve_layout(spec_or_key: GridLayoutSpec | str | int) -> GridLayoutSpec | None:
    if isinstance(spec_or_key, GridLayoutSpec):
        return spec_or_key
    if isinstance(spec_or_key, int):
        k = DEFAULT_COUNT_TO_LAYOUT.get(spec_or_key)
        return GRID_PRESETS.get(k) if k else None
    key = str(spec_or_key).strip().lower()
    if key in GRID_PRESETS:
        return GRID_PRESETS[key]
    if 'x' in key:
        parts = key.replace('custom:', '').split('x', 1)
        if len(parts) == 2 and parts[0].isdigit() and parts[1].isdigit():
            return make_rect_layout(int(parts[0]), int(parts[1]))
    if key.isdigit():
        return resolve_layout(int(key))
    return None


class CustomGridDialog(QDialog):
    """Choose any custom Columns × Rows non-square grid layout."""

    def __init__(self, cols: int = 4, rows: int = 3, parent: QWidget | None = None):
        super().__init__(parent)
        self.setWindowTitle('Custom Grid Layout')
        self.setMinimumWidth(300)
        self.setStyleSheet(APP_STYLE)
        self.layout_spec: GridLayoutSpec | None = None

        root = QVBoxLayout(self)
        root.setContentsMargins(18, 16, 18, 16)
        root.setSpacing(10)

        form = QFormLayout()
        root.addLayout(form)

        self.cols_spin = QSpinBox()
        self.cols_spin.setRange(1, 8)
        self.cols_spin.setValue(max(1, min(8, cols)))
        form.addRow('Columns', self.cols_spin)

        self.rows_spin = QSpinBox()
        self.rows_spin.setRange(1, 8)
        self.rows_spin.setValue(max(1, min(8, rows)))
        form.addRow('Rows', self.rows_spin)

        self.preview_lbl = QLabel()
        self.preview_lbl.setObjectName('help')
        root.addWidget(self.preview_lbl)

        self.cols_spin.valueChanged.connect(self._update_preview)
        self.rows_spin.valueChanged.connect(self._update_preview)
        self._update_preview()

        btns = QHBoxLayout()
        btns.addStretch()
        c_btn = QPushButton('Cancel')
        c_btn.clicked.connect(self.reject)
        btns.addWidget(c_btn)
        ok_btn = QPushButton('Apply')
        ok_btn.setObjectName('go')
        ok_btn.clicked.connect(self._apply)
        btns.addWidget(ok_btn)
        root.addLayout(btns)

    def _update_preview(self) -> None:
        c, r = self.cols_spin.value(), self.rows_spin.value()
        self.preview_lbl.setText(f'{c} × {r} grid = {c * r} tiles')

    def _apply(self) -> None:
        self.layout_spec = make_rect_layout(self.cols_spin.value(), self.rows_spin.value())
        self.accept()


class RotationCameraDialog(QDialog):
    """Edit the rotation playlist without changing the grid until Apply."""

    def __init__(self, window):
        super().__init__(window)
        self.setWindowTitle('Choose cameras for rotation')
        self.resize(420, 480)
        root = QVBoxLayout(self)
        root.addWidget(QLabel('Check a source to select all its cameras.'))
        self.tree = QTreeWidget()
        self.tree.setHeaderHidden(True)
        root.addWidget(self.tree)
        for sid, src in window.sources.items():
            key = source_key(sid)
            chosen = set(window.tour_cameras.get(key, ()))
            group = QTreeWidgetItem(self.tree, [src.name])
            group.setIcon(0, color_icon(window.source_color(sid)))
            group.setData(0, Qt.UserRole, key)
            group.setFlags(group.flags() | Qt.ItemIsAutoTristate | Qt.ItemIsUserCheckable)
            for ch, name in src.channels:
                item = QTreeWidgetItem(group, [f'Ch {ch:02d}  {name}'])
                item.setData(0, Qt.UserRole, ch)
                item.setCheckState(0, Qt.Checked if ch in chosen else Qt.Unchecked)
            group.setExpanded(bool(chosen) or len(window.sources) <= 3)
        buttons = QHBoxLayout()
        self.count = QLabel()
        buttons.addWidget(self.count)
        buttons.addStretch()
        for title, callback in [('Cancel', self.reject), ('Apply', self.accept)]:
            button = QPushButton(title)
            button.clicked.connect(callback)
            if title == 'Apply':
                button.setObjectName('go')
                button.setDefault(True)
            buttons.addWidget(button)
        root.addLayout(buttons)
        self.tree.itemChanged.connect(self._update_count)
        self._update_count()

    def selection(self) -> dict[str, list[int]]:
        result = {}
        for i in range(self.tree.topLevelItemCount()):
            group = self.tree.topLevelItem(i)
            result[group.data(0, Qt.UserRole)] = [
                child.data(0, Qt.UserRole) for j in range(group.childCount())
                if (child := group.child(j)).checkState(0) == Qt.Checked
            ]
        return result

    def _update_count(self):
        self.count.setText(f'{sum(map(len, self.selection().values()))} selected')


class SourceSignals(QObject):
    status = Signal(str, str)       # source_id, message
    transport = Signal(str, str)    # source_id, 'DIRECT' | 'RELAY' | 'SDK' | 'DIRECT ONLY'
    meta = Signal(str, int)         # source_id, channel_count
    done = Signal(str, object, str)  # source_id, session, final message
    restored = Signal(str, object, str)
    a_signed_in = Signal(object, str, object)
    a_status = Signal(object, str, bool)
    test_done = Signal(str, str)    # source_id, test result


class AuthEvents(QObject):
    signed_in = Signal(object)
    refreshed = Signal(object)
    signed_out = Signal()
    failed = Signal(str)


class EasyLiveDialog(QDialog):
    """Sign-in and device sync dialog for EasyLive P2P V3."""

    remember_changed = Signal(object, bool)
    signing_out = Signal(object)
    connect_a = None  # Synchronous callback. Keep passwords out of Qt string signals.

    def __init__(
        self,
        parent: QWidget | None = None,
        account: CloudAccount | None = None,
        selected_sn: str = '',
        decrypt_key: str = '',
        client: EasyLiveClient | None = None,
    ):
        super().__init__(parent)
        self.setWindowTitle('EasyLive · V3 and P2P(A)')
        self.setMinimumWidth(500)
        self.setStyleSheet(APP_STYLE)
        self.client = client or EasyLiveClient()
        self.account: CloudAccount | None = account
        self.signed_out_existing: bool = False
        self.selected_sn: str = selected_sn
        self.decrypt_key: str = decrypt_key
        self.use_easylive_mode: bool = False
        self.countries: list[Country] = load_countries()
        self._busy = False

        # The worker may finish after the dialog closes. Qt disconnects deleted receivers.
        self.auth_signals = AuthEvents()
        self.auth_signals.signed_in.connect(self._on_signed_in)
        self.auth_signals.refreshed.connect(self._on_refreshed)
        self.auth_signals.signed_out.connect(self._on_signed_out)
        self.auth_signals.failed.connect(self._on_failed)

        root = QVBoxLayout(self)
        root.setContentsMargins(20, 18, 20, 18)
        root.setSpacing(12)

        heading = QLabel('EasyLive · V3 and P2P(A)')
        heading.setObjectName('name')
        root.addWidget(heading)

        note = QLabel(
            'Sign in once to sync both recorder lists. Keep me signed in saves the V3 session '
            'and, when P2P(A) is included, the account password in macOS Keychain. '
            'Stream keys stay in memory.'
        )
        note.setObjectName('help')
        note.setWordWrap(True)
        root.addWidget(note)

        # Signed-out login form
        self.login_panel = QWidget(self)
        login_form = QFormLayout(self.login_panel)
        login_form.setContentsMargins(0, 4, 0, 4)
        login_form.setSpacing(9)

        self.country_box = QComboBox()
        self.country_box.setEditable(True)
        self.country_box.setInsertPolicy(QComboBox.NoInsert)
        for c in self.countries:
            self.country_box.addItem(c.label, c)
        completer = self.country_box.completer()
        if completer:
            completer.setCaseSensitivity(Qt.CaseInsensitive)
            completer.setFilterMode(Qt.MatchContains)
        default_idx = next((i for i, c in enumerate(self.countries) if c.abbr == 'TH'), -1)
        if default_idx < 0:
            default_idx = next((i for i, c in enumerate(self.countries) if c.abbr == 'SG'), 0)
        if 0 <= default_idx < self.country_box.count():
            self.country_box.setCurrentIndex(default_idx)
        login_form.addRow('Country / Region', self.country_box)

        self.account_edit = QLineEdit()
        self.account_edit.setPlaceholderText('Email or phone number')
        login_form.addRow('Account', self.account_edit)

        pw_row = QHBoxLayout()
        pw_row.setSpacing(6)
        self.password_edit = QLineEdit()
        self.password_edit.setEchoMode(QLineEdit.Password)
        self.password_edit.setPlaceholderText('EasyLive password')
        self.password_edit.returnPressed.connect(self._start_login)
        pw_row.addWidget(self.password_edit, 1)
        self.show_pw_btn = QPushButton('Show')
        self.show_pw_btn.setCheckable(True)
        self.show_pw_btn.toggled.connect(self._toggle_pw)
        pw_row.addWidget(self.show_pw_btn)
        login_form.addRow('Password', pw_row)
        self.include_a = QCheckBox('Also sync Easy7 P2P(A) recorders')
        self.include_a.setChecked(True)
        login_form.addRow(self.include_a)

        root.addWidget(self.login_panel)

        # Signed-in account & device panel
        self.account_panel = QWidget(self)
        acct_form = QFormLayout(self.account_panel)
        acct_form.setContentsMargins(0, 4, 0, 4)
        acct_form.setSpacing(9)

        self.acct_summary = QLabel()
        self.acct_summary.setObjectName('ok')
        self.acct_summary.setWordWrap(True)
        acct_form.addRow('Signed in', self.acct_summary)

        self.endpoint_label = QLabel()
        self.endpoint_label.setObjectName('help')
        self.endpoint_label.setWordWrap(True)
        acct_form.addRow('Cloud cluster', self.endpoint_label)

        dev_row = QHBoxLayout()
        dev_row.setSpacing(6)
        self.device_box = QComboBox()
        self.device_box.currentIndexChanged.connect(self._sync_selected_sn)
        dev_row.addWidget(self.device_box, 1)
        self.refresh_btn = QPushButton('Refresh')
        self.refresh_btn.clicked.connect(self._start_refresh)
        dev_row.addWidget(self.refresh_btn)
        acct_form.addRow('Synced recorders', dev_row)

        self.manual_sn = QLineEdit()
        self.manual_sn.setPlaceholderText('Optional: add extra recorder SN directly')
        self.manual_sn.textChanged.connect(self._on_manual_sn_changed)
        acct_form.addRow('Extra / Target SN', self.manual_sn)

        self.key_edit = QLineEdit(decrypt_key)
        self.key_edit.setEchoMode(QLineEdit.Password)
        self.key_edit.setPlaceholderText('Optional: stream encryption password (if set on NVR)')
        acct_form.addRow('Stream decrypt key', self.key_edit)

        root.addWidget(self.account_panel)

        self.remember_check = QCheckBox('Keep me signed in on this Mac')
        self.remember_check.setChecked(True)
        self.remember_check.clicked.connect(self._remember_changed)
        root.addWidget(self.remember_check)

        self.feedback = QLabel('')
        self.feedback.setObjectName('help')
        self.feedback.setWordWrap(True)
        root.addWidget(self.feedback)

        buttons = QHBoxLayout()
        buttons.setSpacing(8)
        self.guide_btn = QPushButton('Vendor guide')
        self.guide_btn.clicked.connect(self._open_guide)
        buttons.addWidget(self.guide_btn)
        buttons.addStretch()

        self.signout_btn = QPushButton('Sign out')
        self.signout_btn.setObjectName('danger')
        self.signout_btn.clicked.connect(self._start_logout)
        buttons.addWidget(self.signout_btn)

        self.add_another_btn = QPushButton('Another account')
        self.add_another_btn.clicked.connect(self._switch_to_new_account)
        buttons.addWidget(self.add_another_btn)

        self.signin_btn = QPushButton('Sign in')
        self.signin_btn.setObjectName('go')
        self.signin_btn.clicked.connect(self._start_login)
        buttons.addWidget(self.signin_btn)

        self.use_btn = QPushButton('Add recorders to sidebar')
        self.use_btn.setObjectName('go')
        self.use_btn.clicked.connect(self._accept_easylive)
        buttons.addWidget(self.use_btn)

        self.close_btn = QPushButton('Close')
        self.close_btn.clicked.connect(self.reject)
        buttons.addWidget(self.close_btn)
        root.addLayout(buttons)

        self._refresh_ui()

    def _remember_changed(self, checked: bool):
        if self.account and self.account.authenticated:
            self.remember_changed.emit(self.account, checked)

    def _switch_to_new_account(self) -> None:
        self.remember_check.setChecked(True)
        self.show_pw_btn.setChecked(False)
        self.manual_sn.clear()
        self.key_edit.clear()
        self.decrypt_key = ''
        self.account = None
        self.selected_sn = ''
        self.account_edit.clear()
        self.password_edit.clear()
        self._refresh_ui()
        self.feedback.setObjectName('help')
        self.feedback.setText('Sign in with another EasyLive account to combine its recorders in the same grid.')
        self.feedback.style().polish(self.feedback)

    def _toggle_pw(self, checked: bool) -> None:
        self.password_edit.setEchoMode(QLineEdit.Normal if checked else QLineEdit.Password)
        self.show_pw_btn.setText('Hide' if checked else 'Show')

    def _open_guide(self) -> None:
        QDesktopServices.openUrl(QUrl.fromLocalFile(str(ROOT.parent / 'vms820/Easy7-manual.pdf')))

    def _selected_country(self) -> Country:
        idx = self.country_box.currentIndex()
        if 0 <= idx < len(self.countries):
            c = self.country_box.itemData(idx)
            if isinstance(c, Country):
                return c
        text = self.country_box.currentText().strip().lower()
        for c in self.countries:
            if text in (c.label.lower(), c.name.lower(), c.abbr.lower(), f'+{c.dial}'):
                return c
        return self.countries[0]

    def _set_busy(self, busy: bool, message: str = '') -> None:
        self._busy = busy
        for w in (
            self.country_box,
            self.account_edit,
            self.password_edit,
            self.include_a,
            self.remember_check,
            self.signin_btn,
            self.signout_btn,
            self.add_another_btn,
            self.refresh_btn,
            self.use_btn,
            self.device_box,
            self.manual_sn,
            self.key_edit,
        ):
            w.setEnabled(not busy)
        if message:
            self.feedback.setObjectName('help')
            self.feedback.setText(message)
            self.feedback.style().polish(self.feedback)

    def _refresh_ui(self) -> None:
        signed_in = bool(self.account and self.account.authenticated)
        self.login_panel.setVisible(not signed_in)
        self.account_panel.setVisible(signed_in)
        self.signin_btn.setVisible(not signed_in)
        self.signout_btn.setVisible(signed_in)
        self.add_another_btn.setVisible(signed_in)
        self.use_btn.setVisible(signed_in)
        if signed_in and self.account:
            self.acct_summary.setText(f'{self.account.account} ({self.account.country.name})')
            broker = self.account.relay_web or 'none'
            self.endpoint_label.setText(f'API: {self.account.api_domain}  |  Broker: {broker}')
            self._populate_devices()

    def _populate_devices(self) -> None:
        self.device_box.blockSignals(True)
        self.device_box.clear()
        devices = self.account.devices if self.account else []
        match_idx = 0
        for i, dev in enumerate(devices):
            ch_n = len(dev.resolved_channels())
            self.device_box.addItem(f'{dev.label} [{ch_n} ch]', dev.sn)
            if self.selected_sn and dev.sn == self.selected_sn:
                match_idx = i
        if devices:
            self.device_box.setCurrentIndex(match_idx)
            sn = self.device_box.currentData() or ''
            self.selected_sn = sn
            self.manual_sn.setText(sn)
        else:
            self.device_box.addItem('No linked devices returned', '')
            if self.selected_sn:
                self.manual_sn.setText(self.selected_sn)
        self.device_box.blockSignals(False)

    def _sync_selected_sn(self) -> None:
        sn = self.device_box.currentData()
        if sn:
            self.selected_sn = sn
            self.manual_sn.setText(sn)

    def _on_manual_sn_changed(self, text: str) -> None:
        self.selected_sn = text.strip()

    def _start_login(self) -> None:
        if self._busy:
            return
        acct = self.account_edit.text().strip()
        pw = self.password_edit.text()
        if not acct or not pw:
            self._on_failed('Enter both your EasyLive account and password.')
            return
        country = self._selected_country()
        self._set_busy(True, f'Signing in to {country.api_domain}…')

        def worker():
            try:
                session = self.client.login(acct, pw, country)
                self.auth_signals.signed_in.emit(session)
            except EasyLiveError as exc:
                self.auth_signals.failed.emit(str(exc))
            except Exception:
                self.auth_signals.failed.emit('EasyLive sign-in failed unexpectedly.')

        threading.Thread(target=worker, daemon=True).start()

    def _start_refresh(self) -> None:
        if self._busy or not self.account:
            return
        self._set_busy(True, 'Syncing devices from EasyLive…')
        acct = self.account

        def worker():
            try:
                devices = self.client.list_devices(acct)
                self.auth_signals.refreshed.emit(devices)
            except EasyLiveError as exc:
                self.auth_signals.failed.emit(str(exc))

        threading.Thread(target=worker, daemon=True).start()

    def _start_logout(self) -> None:
        if self._busy or not self.account:
            return
        self._set_busy(True, 'Signing out of EasyLive…')
        acct = self.account
        self.account = None  # Closing during the network request must not re-add this account.
        self.signing_out.emit(acct)

        def worker():
            try:
                self.client.logout(acct)
            except Exception:
                acct.clear()
            self.auth_signals.signed_out.emit()

        threading.Thread(target=worker, daemon=True).start()

    def _on_signed_in(self, session: CloudAccount) -> None:
        password = self.password_edit.text()
        self.password_edit.clear()
        self.account = session
        self.selected_sn = session.devices[0].sn if session.devices else ''
        self._set_busy(False)
        self._refresh_ui()
        count = len(session.devices)
        self.feedback.setObjectName('ok')
        self.feedback.setText(f'Signed in. Synced {count} V3 recorder{"s" if count != 1 else ""}.')
        self._remember_changed(self.remember_check.isChecked())
        if self.connect_a and self.include_a.isChecked() and password:
            self.include_a.hide()
            self.include_a.setChecked(False)
            self.feedback.setText(self.feedback.text() + ' Syncing P2P(A)…')
            self.connect_a(self.account_edit.text().strip(), password, self._selected_country(),
                           self.remember_check.isChecked(), session)
        self.feedback.style().polish(self.feedback)

    def _a_status(self, owner, message, failed):
        if self.account is owner and owner is not None:
            self.feedback.setObjectName('err' if failed else 'ok')
            self.feedback.setText(f'V3 · {len(owner.devices)} recorders. {message}')
            self.feedback.style().polish(self.feedback)
        if failed:
            self.include_a.show()
            self.include_a.setChecked(True)

    def _on_refreshed(self, devices: list) -> None:
        if self.account:
            self.account.devices = devices
        self._set_busy(False)
        self._populate_devices()
        self.feedback.setObjectName('ok')
        self.feedback.setText(f'Synced {len(devices)} recorder{"s" if len(devices) != 1 else ""}.')
        self.feedback.style().polish(self.feedback)

    def _on_signed_out(self) -> None:
        self.signed_out_existing = True
        if self.connect_a and not self.parent().a_client:
            self.include_a.show()
            self.include_a.setChecked(True)
        self.show_pw_btn.setChecked(False)
        self.manual_sn.clear()
        self.key_edit.clear()
        self.decrypt_key = ''
        self.account = None
        self.selected_sn = ''
        self.password_edit.clear()
        self._set_busy(False)
        self._refresh_ui()
        self.feedback.setObjectName('help')
        self.feedback.setText('Signed out of EasyLive.')
        self.feedback.style().polish(self.feedback)

    def _on_failed(self, msg: str) -> None:
        self._set_busy(False)
        self.feedback.setObjectName('err')
        self.feedback.setText(msg)
        self.feedback.style().polish(self.feedback)

    def _accept_easylive(self) -> None:
        self.selected_sn = self.manual_sn.text().strip()
        self.decrypt_key = self.key_edit.text().strip()
        if not self.selected_sn and not (self.account and self.account.devices):
            self._on_failed('Select a synced recorder or enter a recorder serial number.')
            return
        self.use_easylive_mode = True
        self.accept()


class AddSourceDialog(QDialog):
    """Add an extra LAN recorder or RTSP/URL camera to connect simultaneously."""

    def __init__(self, parent: QWidget | None = None):
        super().__init__(parent)
        self.setWindowTitle('Add Video Source')
        self.setMinimumWidth(440)
        self.setStyleSheet(APP_STYLE)
        self.created_source: SourceSpec | None = None

        root = QVBoxLayout(self)
        root.setContentsMargins(20, 18, 20, 18)
        root.setSpacing(12)

        heading = QLabel('Add Video Source')
        heading.setObjectName('name')
        root.addWidget(heading)

        form = QFormLayout()
        form.setSpacing(9)
        root.addLayout(form)

        self.kind_box = QComboBox()
        self.kind_box.addItem('Tiandy LAN Recorder (TCP SDK)', 'lan')
        self.kind_box.addItem('RTSP / Direct Stream URL', 'rtsp')
        self.kind_box.currentIndexChanged.connect(self._update_fields)
        form.addRow('Source type', self.kind_box)

        self.name_edit = QLineEdit()
        self.name_edit.setPlaceholderText('e.g. Office NVR or Front Door Cam')
        form.addRow('Display name', self.name_edit)

        self.host_edit = QLineEdit()
        self.host_edit.setPlaceholderText('IP address or hostname')
        self.host_label = QLabel('Recorder IP')
        form.addRow(self.host_label, self.host_edit)

        self.port_spin = QSpinBox()
        self.port_spin.setRange(1, 65535)
        self.port_spin.setValue(3000)
        self.port_label = QLabel('TCP Port')
        form.addRow(self.port_label, self.port_spin)

        self.channels_spin = QSpinBox()
        self.channels_spin.setRange(1, 64)
        self.channels_spin.setValue(20)
        self.channels_label = QLabel('Channels')
        form.addRow(self.channels_label, self.channels_spin)

        self.user_edit = QLineEdit()
        self.user_edit.setPlaceholderText('Optional (blank = use private/viewer.txt)')
        self.user_label = QLabel('Username')
        form.addRow(self.user_label, self.user_edit)

        self.pass_edit = QLineEdit()
        self.pass_edit.setEchoMode(QLineEdit.Password)
        self.pass_edit.setPlaceholderText('Optional (kept in memory only)')
        self.pass_label = QLabel('Password')
        form.addRow(self.pass_label, self.pass_edit)

        self.url_edit = QLineEdit()
        self.url_edit.setPlaceholderText('rtsp://camera.local:554/stream1')
        self.url_label = QLabel('Stream URL')
        form.addRow(self.url_label, self.url_edit)

        self.err_label = QLabel('')
        self.err_label.setObjectName('err')
        root.addWidget(self.err_label)

        btns = QHBoxLayout()
        btns.addStretch()
        cancel_btn = QPushButton('Cancel')
        cancel_btn.clicked.connect(self.reject)
        btns.addWidget(cancel_btn)
        add_btn = QPushButton('Add source')
        add_btn.setObjectName('go')
        add_btn.clicked.connect(self._accept)
        btns.addWidget(add_btn)
        root.addLayout(btns)

        self._update_fields()

    def _update_fields(self) -> None:
        is_lan = self.kind_box.currentData() == 'lan'
        for w in (
            self.host_label,
            self.host_edit,
            self.port_label,
            self.port_spin,
            self.channels_label,
            self.channels_spin,
            self.user_label,
            self.user_edit,
            self.pass_label,
            self.pass_edit,
        ):
            w.setVisible(is_lan)
        for w in (self.url_label, self.url_edit):
            w.setVisible(not is_lan)

    def _accept(self) -> None:
        kind = self.kind_box.currentData()
        name = self.name_edit.text().strip()
        sid = f'{kind}-{secrets.token_hex(4)}'
        if kind == 'lan':
            host = self.host_edit.text().strip()
            if not host:
                self.err_label.setText('Enter a recorder IP or hostname.')
                return
            port = int(self.port_spin.value())
            ch_n = int(self.channels_spin.value())
            self.created_source = SourceSpec(
                source_id=sid,
                name=name or f'LAN {host}:{port}',
                kind='lan',
                host=host,
                port=port,
                username=self.user_edit.text().strip(),
                password=self.pass_edit.text(),
                channels=[(i, f'Channel {i:02d}') for i in range(1, ch_n + 1)],
            )
        else:
            url = self.url_edit.text().strip()
            if not url:
                self.err_label.setText('Enter an RTSP or media stream URL.')
                return
            self.created_source = SourceSpec(
                source_id=sid,
                name=name or QUrl(url).host() or 'RTSP stream',
                kind='rtsp',
                url=url,
                channels=[(1, 'Stream 01')],
            )
        self.accept()


class CameraTree(QTreeWidget):
    def startDrag(self, actions):
        item = self.currentItem()
        if not item or not item.parent():
            return
        drag = QDrag(self)
        self.drag_channel = (item.data(0, Qt.UserRole), item.data(0, Qt.UserRole + 1))
        mime = QMimeData()
        mime.setData('application/x-channel-one', b'camera')
        drag.setMimeData(mime)
        drag.exec(Qt.CopyAction)
        self.drag_channel = None


class VideoCanvas(QLabel):
    """Paint the original pixmap into the current viewport, including while paused."""

    fill = False

    def paintEvent(self, event):
        frame = self.pixmap()
        if frame.isNull():
            super().paintEvent(event)
            return
        painter = QPainter(self)
        painter.fillRect(self.rect(), self.palette().window())
        painter.setRenderHint(QPainter.SmoothPixmapTransform)
        target = QRectF(self.rect())
        source = QRectF(frame.rect())
        mode = Qt.KeepAspectRatioByExpanding if self.fill else Qt.KeepAspectRatio
        size = source.size().scaled(target.size(), mode)
        center = target.center()
        target.setSize(size)
        target.moveCenter(center)
        # The widget clips the oversized edges in Fill mode.
        painter.drawPixmap(target, frame, source)
        painter.end()


class VideoTile(QFrame):
    """Single grid cell that can display any (source, channel, stream) independently."""

    selected = Signal(int)
    maximize_requested = Signal(int)
    stream_toggled = Signal(int)
    auto_requested = Signal(int)
    resized = Signal()
    dropped = Signal(int, object)
    clear_requested = Signal(int)
    snapshot_requested = Signal(int)
    record_toggled = Signal(int)
    recording_result = Signal(object, str)

    def __init__(self, index: int, parent: QWidget | None = None):
        super().__init__(parent)
        self.index = index
        self.assignment: TileAssignment | None = None
        self.source_label: str = ''
        self.channel_label: str = ''
        self.decoder = Decoder()
        self.pending_image: QImage | None = None
        self.last_image: QImage | None = None
        self._frame_times: list[float] = []
        self.stream_started_at = time.monotonic()
        self._recording: TileRecorder | None = None
        self._recordings: set[TileRecorder] = set()
        self._selected = False
        self._has_stream_choice = False
        self.auto_stream = False
        self._transport = ''
        self.rotation_deg: int = 0

        self.setAcceptDrops(True)
        self._press_pos = None
        self.setObjectName('tile')
        self.setSizePolicy(QSizePolicy.Expanding, QSizePolicy.Expanding)
        self.setContextMenuPolicy(Qt.CustomContextMenu)
        self.customContextMenuRequested.connect(self._show_menu)

        layout = QVBoxLayout(self)
        layout.setContentsMargins(0, 0, 0, 0)
        layout.setSpacing(0)

        self.canvas = VideoCanvas(f'{index + 1:02d}')
        self.canvas.setObjectName('tileCanvas')
        self.canvas.setAlignment(Qt.AlignCenter)
        self.canvas.setWordWrap(True)
        self.canvas.setSizePolicy(QSizePolicy.Ignored, QSizePolicy.Ignored)
        layout.addWidget(self.canvas, 1)

        # Sibling overlays never change the canvas size or the grid's minimum width.
        self.bar = QFrame(self)
        self.bar.setObjectName('tileBar')
        self.bar.setFixedHeight(30)
        bar_l = QHBoxLayout(self.bar)
        bar_l.setContentsMargins(7, 2, 5, 2)
        bar_l.setSpacing(5)

        self.title_lbl = QLabel(self)
        self.title_lbl.setObjectName('tileTitle')
        self.title_lbl.setTextFormat(Qt.PlainText)
        self.title_lbl.hide()

        self.transport_lbl = QLabel('')
        self.transport_lbl.setObjectName('tileDirect')
        bar_l.addWidget(self.transport_lbl)
        bar_l.addStretch()

        self.meta_lbl = QLabel('')
        self.meta_lbl.setObjectName('tileMeta')
        bar_l.addWidget(self.meta_lbl)

        self.stream_btn = QPushButton('SUB')
        self.stream_btn.setObjectName('mini')
        self.stream_btn.setToolTip('Switch between Mainstream and Substream')
        self.stream_btn.clicked.connect(lambda: self.stream_toggled.emit(self.index))
        self.stream_btn.setVisible(False)
        bar_l.addWidget(self.stream_btn)

        self.snap_btn = QPushButton('Snap')
        self.snap_btn.setObjectName('mini')
        self.snap_btn.setToolTip('Save PNG snapshot')
        self.snap_btn.clicked.connect(lambda: self.snapshot_requested.emit(self.index))
        self.snap_btn.setVisible(False)
        bar_l.addWidget(self.snap_btn)

        self.rec_btn = QPushButton('Rec')
        self.rec_btn.setObjectName('mini')
        self.rec_btn.setToolTip('Record MP4 locally')
        self.rec_btn.clicked.connect(lambda: self.record_toggled.emit(self.index))
        self.rec_btn.setVisible(False)
        bar_l.addWidget(self.rec_btn)

        self.clear_btn = QPushButton('×')
        self.clear_btn.setObjectName('mini')
        self.clear_btn.setFixedWidth(22)
        self.clear_btn.setToolTip('Clear tile')
        self.clear_btn.clicked.connect(lambda: self.clear_requested.emit(self.index))
        self.clear_btn.setVisible(False)
        bar_l.addWidget(self.clear_btn)

        self.bar.hide()
        self.rec_badge = QLabel('● REC', self)
        self.rec_badge.setObjectName('recDot')
        self.rec_badge.setAttribute(Qt.WA_TransparentForMouseEvents)
        self.rec_badge.hide()
        self.setAttribute(Qt.WA_Hover)
        self.hide_timer = QTimer(self)
        self.hide_timer.setSingleShot(True)
        self.hide_timer.setInterval(2200)
        self.hide_timer.timeout.connect(self.bar.hide)

    def _position_controls(self):
        area = self.contentsRect()
        self.bar.setGeometry(area.left(), area.bottom() - self.bar.height() + 1, area.width(), self.bar.height())
        self.meta_lbl.setVisible(area.width() >= 500)
        self.transport_lbl.setVisible(area.width() >= 340)
        self.snap_btn.setVisible(self.assignment is not None and area.width() >= 260)
        self.rec_btn.setVisible(self.assignment is not None and area.width() >= 200)
        self.stream_btn.setVisible(self._has_stream_choice and area.width() >= 155)
        self._position_badges()

    def set_source_color(self, color: str):
        style = f'QLabel#tileTitle {{border-left: 3px solid {color}}}'
        if self.title_lbl.styleSheet() != style:
            self.title_lbl.setStyleSheet(style)
            self._position_badges()

    def _position_badges(self):
        if self.assignment is None:
            return
        area = self.contentsRect()
        inset = 3 if area.width() < 150 else 5
        available = area.width() - 2 * inset
        if self._recording:
            self.rec_badge.setText('● REC' if area.width() >= 150 else '●')
            self.rec_badge.adjustSize()
            self.rec_badge.move(area.right() - self.rec_badge.width() - inset + 1, area.top() + inset)
            available -= self.rec_badge.width() + inset

        # Keep the channel number readable, even in dense grids with long recorder names.
        number = f'{self.assignment.channel:02d}'
        prefix = f'Ch {number} · ' if available >= 105 else f'{number} · '
        metrics = self.title_lbl.fontMetrics()
        name_width = max(0, min(available, 260) - metrics.horizontalAdvance(prefix) - 14)
        name = metrics.elidedText(' '.join(self.source_label.split()), Qt.ElideRight, name_width)
        self.title_lbl.setText(prefix + name if name else number)
        self.title_lbl.adjustSize()
        self.title_lbl.move(area.left() + inset, area.top() + inset)
        self.title_lbl.show()

    def resizeEvent(self, event):
        super().resizeEvent(event)
        self._position_controls()
        self.resized.emit()

    def _show_controls(self):
        if self.assignment is not None and self.height() >= self.bar.height() + self.title_lbl.height() + 8:
            self.bar.show()
            self.hide_timer.start()

    def event(self, event):
        if event.type() in (QEvent.HoverMove, QEvent.HoverEnter):
            self._show_controls()
        elif event.type() in (QEvent.HoverLeave, QEvent.Hide):
            self.hide_timer.stop()
            self.bar.hide()
        return super().event(event)

    def set_selected(self, selected: bool) -> None:
        self._selected = selected
        self.setObjectName('tileSelected' if selected else 'tile')
        self.style().polish(self)

    def reset_activity(self):
        self.stream_started_at = time.monotonic()
        self._frame_times.clear()

    @property
    def last_frame_at(self) -> float | None:
        return self._frame_times[-1] if self._frame_times else None

    def assign(self, source: SourceSpec, channel: int, stream: int) -> None:
        self.stop_recording()
        self.assignment = TileAssignment(source.source_id, int(channel), int(stream))
        self.source_label = source.name
        self.channel_label = source.channel_name(channel)
        self.decoder.reset()
        self.pending_image = None
        self.last_image = None
        self.reset_activity()
        self.title_lbl.setToolTip(f'Ch {channel:02d} · {source.name} · {self.channel_label}')
        self.stream_btn.setText('MAIN' if stream == 0 else 'SUB')
        self._has_stream_choice = source.kind != 'rtsp'
        self._position_controls()
        self.set_transport('')
        if self.underMouse():
            self._show_controls()
        self.clear_btn.setVisible(True)
        self.meta_lbl.setText('')
        self.canvas.setPixmap(QPixmap())
        self.canvas.setText(f'{source.name}\n{self.channel_label} — Ready')

    def clear_slot(self) -> None:
        self.stop_recording()
        self.assignment = None
        self.auto_stream = False
        self._has_stream_choice = False
        self.hide_timer.stop()
        self.bar.hide()
        self.source_label = ''
        self.channel_label = ''
        self.decoder.reset()
        self.pending_image = None
        self.last_image = None
        self._frame_times.clear()
        self._transport = ''
        self.title_lbl.hide()
        self.title_lbl.clear()
        self.title_lbl.setToolTip('')
        self.transport_lbl.setText('')
        self.meta_lbl.setText('')
        for b in (self.stream_btn, self.snap_btn, self.rec_btn, self.clear_btn):
            b.setVisible(False)
        self.canvas.setPixmap(QPixmap())
        self.canvas.setText(f'{self.index + 1:02d}')

    def set_transport(self, transport: str) -> None:
        self._transport = transport
        self.transport_lbl.setToolTip(
            'Easy7 has no current route report for this stream. Relay is possible.'
            if transport == 'SDK' else '')
        if transport in ('RELAY', 'SDK'):
            self.transport_lbl.setObjectName('tileRelay')
            self.transport_lbl.setText('RELAY' if transport == 'RELAY' else 'P2P(A)')
        elif transport in ('DIRECT', 'DIRECT ONLY'):
            self.transport_lbl.setObjectName('tileDirect')
            self.transport_lbl.setText(transport)
        else:
            self.transport_lbl.setText(transport)
        self.transport_lbl.style().polish(self.transport_lbl)

    def set_status_text(self, text: str) -> None:
        if self.last_image is None:
            self.canvas.setText(text)

    def push_packet(self, kind: int, data: bytes) -> None:
        decoder = self.decoder
        assignment = self.assignment
        for img in decoder.decode(kind, data):
            if self.decoder is not decoder or self.assignment is not assignment:
                return
            self.pending_image = img
            now = time.monotonic()
            self._frame_times.append(now)
            if len(self._frame_times) > 30:
                self._frame_times = self._frame_times[-30:]

    def rotate_view(self, delta: int = 90) -> int:
        self.rotation_deg = (self.rotation_deg + int(delta)) % 360
        if self.last_image is not None:
            self.pending_image = self.last_image
            self.paint_pending()
        return self.rotation_deg

    def _oriented_image(self, img: QImage) -> QImage:
        if self.rotation_deg:
            return img.transformed(QTransform().rotate(self.rotation_deg), Qt.SmoothTransformation)
        return img

    def paint_pending(self) -> bool:
        if self.pending_image is None:
            return False
        img = self.pending_image
        self.pending_image = None
        self.last_image = img
        shown = self._oriented_image(img)
        self.canvas.setPixmap(QPixmap.fromImage(shown))
        fps = 0.0
        if len(self._frame_times) >= 2:
            dt = self._frame_times[-1] - self._frame_times[0]
            if dt > 0.05:
                fps = (len(self._frame_times) - 1) / dt
        rot_tag = f' · {self.rotation_deg}°' if self.rotation_deg else ''
        self.meta_lbl.setText(
            f'{img.width()}×{img.height()} · {fps:.0f}fps{rot_tag}' if fps else f'{img.width()}×{img.height()}{rot_tag}'
        )
        return True

    def save_snapshot(self, directory: Path = SNAPSHOT_DIR) -> Path | None:
        if self.last_image is None or self.assignment is None:
            return None
        directory.mkdir(parents=True, exist_ok=True)
        ts = datetime.now().strftime('%Y%m%d_%H%M%S')
        safe_src = ''.join(c if c.isalnum() or c in '-_' else '_' for c in self.source_label)[:24] or 'source'
        path = directory / f'{safe_src}_ch{self.assignment.channel:02d}_{ts}.png'
        if self._oriented_image(self.last_image).save(str(path), 'PNG'):
            return path
        return None

    def toggle_recording(self, directory: Path = RECORDING_DIR) -> tuple[bool, Path | None]:
        if self._recording:
            return False, self.stop_recording()
        if self.assignment is None:
            return False, None
        ts = datetime.now().strftime('%Y%m%d_%H%M%S_%f')
        safe_src = ''.join(c if c.isalnum() or c in '-_' else '_' for c in self.source_label)[:24] or 'source'
        path = directory / f'{safe_src}_ch{self.assignment.channel:02d}_{ts}.mp4'
        rec = TileRecorder(path)
        rec.finished.connect(self._recording_finished, Qt.QueuedConnection)
        self._recordings.add(rec)
        self.decoder.set_recorder(rec)
        self._recording = rec
        self._position_badges()
        self.rec_badge.show()
        self.rec_btn.setObjectName('miniRec')
        self.rec_btn.setText('● REC')
        self.rec_btn.style().polish(self.rec_btn)
        return True, path

    def stop_recording(self) -> Path | None:
        rec = self._recording
        if rec is None:
            return None
        self.decoder.set_recorder(None)
        self._recording = None
        self.rec_badge.hide()
        self._position_badges()
        self.rec_btn.setObjectName('mini')
        self.rec_btn.setText('Rec')
        self.rec_btn.style().polish(self.rec_btn)
        rec.finish()
        return rec.path

    def _recording_finished(self, rec: TileRecorder) -> None:
        # A slow close from a previous assignment must never stop its replacement.
        if self._recording is rec:
            self.stop_recording()
        self._recordings.discard(rec)
        self.recording_result.emit(rec.path, rec.error)

    def dragEnterEvent(self, event):
        source = event.source()
        if isinstance(source, (VideoTile, CameraTree)) and source.window() is self.window() and source is not self:
            event.acceptProposedAction()

    def dropEvent(self, event):
        source = event.source()
        if isinstance(source, (VideoTile, CameraTree)) and source.window() is self.window():
            self.dropped.emit(self.index, source)
            event.acceptProposedAction()

    def mouseMoveEvent(self, event):
        if (self._press_pos is not None and self.assignment and event.buttons() & Qt.LeftButton
                and (event.position().toPoint() - self._press_pos).manhattanLength() >= QApplication.startDragDistance()):
            self._press_pos = None
            drag = QDrag(self)
            mime = QMimeData()
            mime.setData('application/x-channel-one', b'tile')
            drag.setMimeData(mime)
            drag.setPixmap(self.title_lbl.grab())
            drag.exec(Qt.MoveAction)
        else:
            super().mouseMoveEvent(event)

    def mousePressEvent(self, event):
        self._press_pos = event.position().toPoint() if event.button() == Qt.LeftButton else None
        self._show_controls()
        self.selected.emit(self.index)
        if self._press_pos is not None:
            event.accept()
        else:
            super().mousePressEvent(event)

    def mouseDoubleClickEvent(self, event):
        self.selected.emit(self.index)
        self.maximize_requested.emit(self.index)
        super().mouseDoubleClickEvent(event)

    def _show_menu(self, pos) -> None:
        self.selected.emit(self.index)
        menu = QMenu(self)
        if self.assignment is not None:
            if self._has_stream_choice:
                auto = menu.addAction('Auto quality')
                auto.setCheckable(True)
                auto.setChecked(self.auto_stream)
                auto.triggered.connect(lambda: self.auto_requested.emit(self.index))
                a_stream = menu.addAction(
                    'Switch to Mainstream' if self.assignment.stream == 1 else 'Switch to Substream'
                )
                a_stream.triggered.connect(lambda: self.stream_toggled.emit(self.index))
            rot_lbl = f'Rotate View 90° ({self.rotation_deg}°)' if self.rotation_deg else 'Rotate View 90°'
            a_rot = menu.addAction(rot_lbl)
            a_rot.triggered.connect(lambda: self.rotate_view(90))
            a_snap = menu.addAction('Save Snapshot (PNG)')
            a_snap.triggered.connect(lambda: self.snapshot_requested.emit(self.index))
            a_rec = menu.addAction('Stop Recording' if self._recording else 'Start Local Recording (MP4)')
            a_rec.triggered.connect(lambda: self.record_toggled.emit(self.index))
            menu.addSeparator()
            a_max = menu.addAction('Maximize / Restore Tile')
            a_max.triggered.connect(lambda: self.maximize_requested.emit(self.index))
            a_clear = menu.addAction('Clear Tile')
            a_clear.triggered.connect(lambda: self.clear_requested.emit(self.index))
        else:
            a_max = menu.addAction('Maximize / Restore Tile')
            a_max.triggered.connect(lambda: self.maximize_requested.emit(self.index))
        if self.window().isFullScreen():
            menu.addSeparator()
            menu.addAction('Exit fullscreen', self.window().showNormal)
        menu.exec(self.mapToGlobal(pos))


class Window(QWidget):
    """Multi-source, multi-channel live VMS viewer (Easy7 capabilities without captcha or limits)."""

    def __init__(self, store: SessionStore | None = None, client: EasyLiveClient | None = None):
        super().__init__()
        self.setWindowTitle('Channel One')
        self.resize(1280, 780)
        self.setMinimumSize(860, 540)
        self.setStyleSheet(APP_STYLE)

        self.easylive_client = client or EasyLiveClient()
        self.a_client = None
        self._a_pending = None
        self._a_cancelled = False
        self._a_restoring = False
        self._a_resume = False
        self._a_recover_after = 0.0
        self._a_handle = None
        self._a_owner = None
        self._a_restore_failed = False
        self._a_remember = False
        self.store = store or SessionStore()
        self.saved_sessions: dict[str, CloudAccount | None] = {}
        self._loading_settings = True
        self.fill_video = False
        self.accounts: list[CloudAccount] = []
        self.sources: dict[str, SourceSpec] = {}
        self.sessions: dict[str, Session] = {}
        self.source_status: dict[str, str] = {}
        self.source_transport: dict[str, str] = {}
        self.live_active: bool = False
        self.closing: bool = False

        self.current_layout: GridLayoutSpec = GRID_PRESETS['2x2']
        self.grid_size: int = self.current_layout.count
        self._max_grid_rows: int = 4
        self._max_grid_cols: int = 4
        self.maximized_tile: int | None = None
        self.selected_tile: int = 0
        self.default_stream = AUTO_STREAM
        self.quality_timer = QTimer(self)
        self.quality_timer.setSingleShot(True)
        self.quality_timer.setInterval(250)
        self.quality_timer.timeout.connect(self._refresh_auto_quality)
        self.page_start_channel: int = 1
        self._last_fill_source_id: str | None = None
        self.auto_rotate: bool = False
        self.rotate_interval_sec: int = 15
        self.rotate_scope = 'active'
        self.tour_cameras: dict[str, list[int]] = {}
        self._rotate_selected_key = ''
        self.rotate_pause_maximized: bool = True
        self.rotate_offset: int = 0
        self.source_colors: dict[str, str] = {}
        self._pacing: dict[str, int] = {}
        self._standby: dict[tuple[str, int], Standby] = {}
        self.rotate_fill_grid = False
        self._rotation_tail: tuple[str, int] | None = None
        self.skip_inactive = False
        self._skip_until: dict[tuple[str, int, int], float] = {}
        self._source_skip_until: dict[str, float] = {}
        self._rotate_due = 0.0
        self.saved_views = {}
        self._pending_slots = {}
        self._last_grid = {}
        self._prefetch: dict[tuple[str, int, int], Decoder] = {}
        self._previews: dict[tuple[str, int, int], tuple[float, QImage]] = {}

        self.signals = SourceSignals(self)
        self.signals.status.connect(self._on_source_status)
        self.signals.transport.connect(self._on_source_transport)
        self.signals.meta.connect(self._on_source_meta)
        self.signals.done.connect(self._on_source_done)
        self.signals.test_done.connect(self._on_test_done)
        self.signals.restored.connect(self._on_restored)
        self.signals.a_signed_in.connect(self._on_a_signed_in)
        self._restoring: set[str] = set()
        self._failed_restores: set[str] = set()

        self._build_ui()
        self._load_settings()
        self._loading_settings = False
        self._update_badge()
        self._rebuild_tree()
        self._apply_grid_layout()
        self._select_tile(0)

        self.timer = QTimer(self)
        self.timer.timeout.connect(self.paintVideo)
        self.timer.start(33)
        self.route_timer = QTimer(self)
        self.route_timer.timeout.connect(self._maintain_playback)
        self.route_timer.timeout.connect(self._refresh_a_routes)
        self.route_timer.start(500)

        self.rotate_timer = QTimer(self)
        self.rotate_timer.timeout.connect(self._rotation_tick)
        self.prefetch_timer = QTimer(self)
        self.prefetch_timer.setSingleShot(True)
        self.prefetch_timer.timeout.connect(self._prepare_next_page)
        if self._last_grid:
            self._load_view(self._last_grid, startup=True)
        self._restore_sessions()

        QShortcut(QKeySequence('F'), self, activated=self.toggle_fullscreen)
        QShortcut(QKeySequence('F11'), self, activated=self.toggle_fullscreen)
        QShortcut(QKeySequence('Escape'), self, activated=self._on_escape)

    def _build_ui(self) -> None:
        root = QVBoxLayout(self)
        root.setContentsMargins(12, 10, 12, 10)
        root.setSpacing(8)

        # Top toolbar
        self.toolbar = QWidget()
        toolbar_layout = QVBoxLayout(self.toolbar)
        toolbar_layout.setContentsMargins(0, 0, 0, 0)
        toolbar_layout.setSpacing(8)
        root.addWidget(self.toolbar)
        top = QHBoxLayout()
        top.setSpacing(6)
        toolbar_layout.addLayout(top)

        self.sidebar_btn = QPushButton('Sources')
        self.sidebar_btn.setCheckable(True)
        self.sidebar_btn.setChecked(True)
        self.sidebar_btn.toggled.connect(self._toggle_sidebar)
        top.addWidget(self.sidebar_btn)

        title = QLabel('Channel One')
        title.setObjectName('name')
        top.addWidget(title)

        self.badge = QLabel('DIRECT FIRST')
        self.badge.setObjectName('state')
        top.addWidget(self.badge)

        self.views_btn = QPushButton('Views')
        self.views_menu = QMenu(self.views_btn)
        self.views_menu.aboutToShow.connect(self._build_views_menu)
        self.views_btn.setMenu(self.views_menu)
        self.resume_check = QAction('Resume live streams on startup', self)
        self.resume_check.setCheckable(True)
        self.resume_check.setChecked(True)
        self.resume_check.toggled.connect(self._save_settings)
        top.addWidget(self.views_btn)
        top.addStretch()

        controls = QHBoxLayout()
        controls.setSpacing(4)
        toolbar_layout.addLayout(controls)

        # Quick grid layout selector (square, non-square, and asymmetric)
        self.layout_btns: dict[str, QPushButton] = {}
        for key, lbl, tip in (
            ('1x1', '1', '1×1 (Single)'),
            ('2x2', '4', '2×2 (4 tiles)'),
            ('1+5', '6', '1+5 Featured (6 tiles)'),
            ('3x3', '9', '3×3 (9 tiles)'),
            ('4x3', '12', '4×3 Non-square (12 tiles)'),
            ('4x4', '16', '4×4 (16 tiles)'),
        ):
            btn = QPushButton(lbl)
            btn.setObjectName('gridPreset')
            btn.setCheckable(True)
            btn.setToolTip(tip)
            btn.clicked.connect(lambda _=False, k=key: self.set_grid_layout(k))
            self.layout_btns[key] = btn
            controls.addWidget(btn)

        self.more_layouts_btn = QPushButton('Layouts')
        self.more_layouts_btn.setToolTip('More non-square, asymmetric, and custom C×R grids')
        more_menu = QMenu(self.more_layouts_btn)
        for key in ('2x1', '3x2', '1+5', '4x2', '1+7', '4x3', '3x4', '1+11', '1+12', '5x4', '5x5'):
            spec = GRID_PRESETS[key]
            act = more_menu.addAction(spec.label)
            act.triggered.connect(lambda _=False, k=key: self.set_grid_layout(k))
        more_menu.addSeparator()
        custom_act = more_menu.addAction('Custom (Cols × Rows)…')
        custom_act.triggered.connect(self.open_custom_grid_dialog)
        self.more_layouts_btn.setMenu(more_menu)
        controls.addWidget(self.more_layouts_btn)

        controls.addStretch()
        self.prev_page_btn = QPushButton('◀')
        self.prev_page_btn.setFixedWidth(30)
        self.prev_page_btn.setToolTip('Previous channel page')
        self.prev_page_btn.clicked.connect(lambda: self.step_page(-1))
        controls.addWidget(self.prev_page_btn)

        self.next_page_btn = QPushButton('▶')
        self.next_page_btn.setFixedWidth(30)
        self.next_page_btn.setToolTip('Next channel page')
        self.next_page_btn.clicked.connect(lambda: self.step_page(1))
        controls.addWidget(self.next_page_btn)

        self.rotate_btn = QPushButton('Rotate')
        self.rotate_btn.setCheckable(True)
        self.rotate_btn.setToolTip('Auto-rotate through camera pages on a dwell timer')
        self.rotate_btn.toggled.connect(self._toggle_rotation)
        controls.addWidget(self.rotate_btn)

        self.rotate_cfg_btn = QPushButton(f'{self.rotate_interval_sec}s')
        self.rotate_cfg_btn.setToolTip('Auto-rotate dwell interval & source scope')
        rot_menu = QMenu(self.rotate_cfg_btn)
        self._rotate_interval_actions: dict[int, QAction] = {}
        for sec in (5, 10, 15, 30, 60, 120):
            act = rot_menu.addAction(f'Every {sec}s')
            act.setCheckable(True)
            act.setChecked(sec == self.rotate_interval_sec)
            act.triggered.connect(lambda _=False, s=sec: self.set_rotate_interval(s))
            self._rotate_interval_actions[sec] = act
        rot_menu.addSeparator()
        self._rotate_scope_actions = {}
        for key, title in ROTATION_SCOPES.items():
            action = rot_menu.addAction(f'Scope: {title}')
            action.setCheckable(True)
            action.setChecked(self.rotate_scope == key)
            action.triggered.connect(lambda _=False, k=key: self.set_rotate_scope(k))
            self._rotate_scope_actions[key] = action
        self._choose_cameras_act = rot_menu.addAction('Choose cameras (0)…')
        self._choose_cameras_act.triggered.connect(self._choose_rotation_cameras)
        rot_menu.addSeparator()
        self.prefetch_action = rot_menu.addAction('Prefetch next page')
        self.prefetch_action.setCheckable(True)
        self.prefetch_action.setChecked(True)
        self.prefetch_action.toggled.connect(self._prefetch_changed)
        self.standby_action = rot_menu.addAction(f'Keep recent cameras warm ({STANDBY_SECONDS}s)')
        self.standby_action.setCheckable(True)
        self.standby_action.setChecked(True)
        self.standby_action.toggled.connect(self._standby_changed)
        self._rotate_fill_act = rot_menu.addAction('Always fill grid')
        self._rotate_fill_act.setCheckable(True)
        self._rotate_fill_act.toggled.connect(self.set_rotate_fill_grid)
        self._skip_inactive_act = rot_menu.addAction('Skip inactive cameras')
        self._skip_inactive_act.setCheckable(True)
        self._skip_inactive_act.toggled.connect(self.set_skip_inactive)
        self._rotate_pause_act = rot_menu.addAction('Pause while tile is maximized')
        self._rotate_pause_act.setCheckable(True)
        self._rotate_pause_act.setChecked(True)
        self._rotate_pause_act.toggled.connect(self._set_rotate_pause_maximized)
        self.rotate_cfg_btn.setMenu(rot_menu)
        controls.addWidget(self.rotate_cfg_btn)

        controls.addStretch()
        self.stream_box = QComboBox()
        self.stream_box.addItem('Auto quality', AUTO_STREAM)
        self.stream_box.setToolTip('Auto uses Mainstream for large or maximized tiles and Substream for small ones.')
        self.stream_box.addItem('Substream', 1)
        self.stream_box.addItem('Mainstream', 0)
        self.stream_box.currentIndexChanged.connect(self._on_default_stream_changed)
        controls.addWidget(self.stream_box)

        controls.addSpacing(6)
        self.fit_btn = QPushButton('Fit')
        self.video_fill_btn = QPushButton('Fill')
        self.fit_btn.setToolTip('Show the complete frame')
        self.video_fill_btn.setToolTip('Cover each tile by cropping the edges without stretching')
        for button in (self.fit_btn, self.video_fill_btn):
            button.setCheckable(True)
            controls.addWidget(button)
        self.fit_btn.setChecked(True)
        self.fit_btn.clicked.connect(lambda: self.set_video_fill(False))
        self.video_fill_btn.clicked.connect(lambda: self.set_video_fill(True))

        self.relay_check = QCheckBox('Allow relay fallback')
        self.relay_check.setChecked(False)
        self.relay_check.setToolTip(
            'EasyLive V3 tries direct first. For Easy7 P2P(A), sign in with this off to block '
            'RTMP relay, or on to let Easy7 use relay from the start. Changing modes requires a new A sign-in.'
        )
        self.relay_check.toggled.connect(self._on_policy_toggled)

        self.reconnect_check = QCheckBox('Auto-reconnect')
        self.reconnect_check.setChecked(True)
        self.reconnect_check.toggled.connect(self._save_settings)

        self.snap_btn = QPushButton('Snapshot')
        self.snap_btn.clicked.connect(lambda: self._snapshot_tile(self.selected_tile))
        top.addWidget(self.snap_btn)

        self.rec_btn = QPushButton('Record')
        self.rec_btn.clicked.connect(lambda: self._toggle_record_tile(self.selected_tile))
        top.addWidget(self.rec_btn)

        self.full_btn = QPushButton('Fullscreen')
        self.full_btn.setToolTip('Show just the grid (F or F11). Press Esc to return.')
        self.full_btn.clicked.connect(self.toggle_fullscreen)
        top.addWidget(self.full_btn)

        self.go = QPushButton('Connect')
        self.go.setObjectName('go')
        self.go.clicked.connect(self.toggle_live)
        top.addWidget(self.go)

        # Main splitter: Sidebar | Multi-tile Video Grid
        self.splitter = QSplitter(Qt.Horizontal)
        root.addWidget(self.splitter, 1)

        # Sidebar
        self.sidebar = QWidget()
        self.sidebar.setMinimumWidth(240)
        self.sidebar.setMaximumWidth(380)
        sb = QVBoxLayout(self.sidebar)
        sb.setContentsMargins(0, 0, 4, 0)
        sb.setSpacing(7)

        add_row = QHBoxLayout()
        add_row.setSpacing(6)
        self.easylive_btn = QPushButton('+ EasyLive')
        self.easylive_btn.setToolTip('Sign in once for V3 and P2P(A)')
        self.easylive_btn.setObjectName('go')
        self.easylive_btn.clicked.connect(self.open_easylive_dialog)
        add_row.addWidget(self.easylive_btn, 1)

        self.add_source_btn = QPushButton('+ LAN / RTSP')
        self.add_source_btn.clicked.connect(self.open_add_source_dialog)
        add_row.addWidget(self.add_source_btn, 1)
        sb.addLayout(add_row)
        self.a_btn = QPushButton('P2P(A) only…')
        self.a_btn.clicked.connect(self._open_p2pa)
        sb.addWidget(self.a_btn)
        self.restore_btn = QPushButton('Saved sign-in unavailable')
        recovery = QMenu(self.restore_btn)
        recovery.addAction('Retry saved sign-ins', self._restore_sessions)
        recovery.addAction('Forget unavailable sign-ins', self._forget_failed_sessions)
        self.restore_btn.setMenu(recovery)
        self.restore_btn.hide()
        sb.addWidget(self.restore_btn)

        self.filter_edit = QLineEdit()
        self.filter_edit.setPlaceholderText('Filter sources or channels…')
        self.filter_edit.textChanged.connect(self._filter_tree)
        sb.addWidget(self.filter_edit)

        self.empty_sources = QLabel('Sign in to EasyLive or Easy7 P2P(A), or add a camera by address.')
        self.empty_sources.setWordWrap(True)
        self.empty_sources.setObjectName('help')
        sb.addWidget(self.empty_sources)
        self.tree = CameraTree()
        self.tree.setDragEnabled(True)
        self.tree.setDragDropMode(QTreeWidget.DragOnly)
        self.tree.setHeaderHidden(True)
        self.tree.setIndentation(14)
        self.tree.currentItemChanged.connect(self._rotation_selection_changed)
        self.tree.itemClicked.connect(self._on_tree_clicked)
        self.tree.itemDoubleClicked.connect(self._on_tree_double_clicked)
        self.tree.setContextMenuPolicy(Qt.CustomContextMenu)
        self.tree.customContextMenuRequested.connect(self._on_tree_menu)
        sb.addWidget(self.tree, 1)

        sb_actions = QHBoxLayout()
        sb_actions.setSpacing(6)
        self.add_grid_btn = QPushButton('Add to grid')
        self.add_grid_btn.setToolTip('Add selected channel to the next empty tile (auto-expands grid if full)')
        self.add_grid_btn.clicked.connect(self._add_selected_tree_to_grid)
        sb_actions.addWidget(self.add_grid_btn, 1)

        self.fill_btn = QPushButton('Fill grid')
        self.fill_btn.setToolTip('Fill current grid with consecutive channels from the selected source')
        self.fill_btn.clicked.connect(self._fill_from_selected_tree)
        sb_actions.addWidget(self.fill_btn, 1)
        sb.addLayout(sb_actions)

        sb_actions2 = QHBoxLayout()
        sb_actions2.setSpacing(6)
        self.test_btn = QPushButton('Test login')
        self.test_btn.clicked.connect(self._test_selected_source)
        sb_actions2.addWidget(self.test_btn, 1)

        self.clear_grid_btn = QPushButton('Clear grid')
        self.clear_grid_btn.clicked.connect(self.clear_all_tiles)
        sb_actions2.addWidget(self.clear_grid_btn, 1)
        sb.addLayout(sb_actions2)

        self.skip_check = QCheckBox('Skip inactive cameras in rotation')
        self.skip_check.setToolTip(
            'Replace cameras with no decoded video for 5 seconds after connection. '
            'Retry after 1 minute. Manual viewing stays available.'
        )
        self.skip_check.toggled.connect(self.set_skip_inactive)
        sb.addWidget(self.skip_check)
        sb.addWidget(self.reconnect_check)
        sb.addWidget(self.relay_check)
        self.splitter.addWidget(self.sidebar)

        # Video Grid container
        self.grid_host = QWidget()
        self.grid_layout = QGridLayout(self.grid_host)
        self.grid_layout.setContentsMargins(0, 0, 0, 0)
        self.grid_layout.setSpacing(2)

        self.tiles: list[VideoTile] = []
        self._ensure_tiles(16)

        self.splitter.addWidget(self.grid_host)
        self.splitter.setSizes([275, 1005])
        self.splitter.setStretchFactor(0, 0)
        self.splitter.setStretchFactor(1, 1)

        # Bottom status line
        self.hint = QLabel(
            'Select a tile, then choose a channel. Double-click a stream to maximize it.'
        )
        self.hint.setObjectName('help')
        self.hint.setWordWrap(True)
        root.addWidget(self.hint)
        # A successful close on another tile must not hide a recording error.
        self.recording_error = QLabel()
        self.recording_error.setObjectName('err')
        self.recording_error.setWordWrap(True)
        self.recording_error.setTextFormat(Qt.RichText)
        self.recording_error.linkActivated.connect(self.recording_error.hide)
        self.recording_error.hide()
        root.addWidget(self.recording_error)

    # ---- Non-secret settings persistence ----

    def _load_settings(self) -> None:
        if not SETTINGS_FILE.exists():
            return
        try:
            data = json.loads(SETTINGS_FILE.read_text(encoding='utf-8'))
        except Exception:
            return
        if not isinstance(data, dict):
            return
        handles = data.get('saved_sessions')
        for handle in handles if isinstance(handles, list) else []:
            if isinstance(handle, str) and len(handle) == 32 and all(c in '0123456789abcdef' for c in handle):
                self.saved_sessions[handle] = None
        a_handle = data.get('saved_p2pa')
        if isinstance(a_handle, str) and len(a_handle) == 32 and all(c in '0123456789abcdef' for c in a_handle):
            self._a_handle = a_handle
        self.set_video_fill(data.get('fill_video') is True)
        self.resume_check.setChecked(data.get('resume_live', True) is True)
        self.prefetch_action.setChecked(data.get('prefetch', True) is True)
        if isinstance(data.get('saved_views'), dict):
            self.saved_views = {k: v for k, v in data['saved_views'].items() if isinstance(v, dict)}
        if isinstance(data.get('last_grid'), dict):
            self._last_grid = data['last_grid']
        saved_layout = data.get('layout_key') or data.get('grid_size')
        if saved_layout is not None:
            spec = resolve_layout(saved_layout)
            if spec is not None:
                self.current_layout = spec
                self.grid_size = spec.count
        self._ensure_tiles(self.grid_size)
        # Older settings used Substream as the default. Upgrade it to Auto once.
        mode = data.get('stream_mode', 0 if data.get('default_stream') == 0 else AUTO_STREAM)
        if mode in (AUTO_STREAM, 0, 1):
            self.stream_box.setCurrentIndex(self.stream_box.findData(mode))
        self.relay_check.setChecked(bool(data.get('allow_relay', False)))
        self.reconnect_check.setChecked(bool(data.get('auto_reconnect', True)))
        if isinstance(data.get('rotate_interval_sec'), int) and 2 <= data['rotate_interval_sec'] <= 600:
            self.set_rotate_interval(int(data['rotate_interval_sec']), save=False)
        def valid_key(key):
            return isinstance(key, str) and len(key) == 64 and all(c in '0123456789abcdef' for c in key)

        selected_key = data.get('rotate_selected_source')
        if valid_key(selected_key):
            self._rotate_selected_key = selected_key
        cameras = data.get('tour_cameras')
        if isinstance(cameras, dict):
            for key, values in cameras.items():
                if valid_key(key) and isinstance(values, list):
                    channels = sorted({ch for ch in values if type(ch) is int and 0 < ch <= 65535})
                    if channels:
                        self.tour_cameras[key] = channels
        self.set_rotate_scope(str(data.get('rotate_scope', 'active')), save=False)
        self.standby_action.setChecked(data.get('warm_standby', True) is True)
        pacing = data.get('recorder_pacing')
        if isinstance(pacing, dict):
            self._pacing = {k: v for k, v in pacing.items() if valid_key(k) and type(v) is int and 0 < v <= 3}
        colors = data.get('source_colors')
        if isinstance(colors, dict):
            for key, value in colors.items():
                if valid_key(key) and isinstance(value, str) and QColor.isValidColorName(value):
                    self.source_colors[key] = QColor(value).name()
        self.set_rotate_fill_grid(data.get('rotate_fill_grid') is True)
        self.set_skip_inactive(data.get('rotate_skip_inactive') is True)
        if 'rotate_pause_maximized' in data:
            self.rotate_pause_maximized = bool(data['rotate_pause_maximized'])
            self._rotate_pause_act.setChecked(self.rotate_pause_maximized)
        for item in data.get('custom_sources') or []:
            kind = item.get('kind')
            sid = str(item.get('source_id') or '')
            if not sid or sid in ('lan-default', 'remote-default') or sid in self.sources or kind not in ('lan', 'rtsp'):
                continue
            if kind == 'lan' and not str(item.get('host') or '').strip():
                continue
            ch_count = max(1, min(64, int(item.get('channel_count', 20 if kind == 'lan' else 1))))
            self.sources[sid] = SourceSpec(
                source_id=sid,
                name=str(item.get('name') or sid),
                kind=kind,
                host=str(item.get('host') or ''),
                port=int(item.get('port') or 3000),
                url=str(item.get('url') or ''),
                channels=[(i, f'Channel {i:02d}') for i in range(1, ch_count + 1)],
            )

    def _collect_pacing(self):
        changed = False
        for src in self.sources.values():
            if src.a_recorder:
                key = hashlib.sha256(src.source_id.encode()).hexdigest()
                remaining = src.a_recorder.pacing.remaining
                if self._pacing.get(key, 0) != remaining:
                    changed = True
                    if remaining:
                        self._pacing[key] = remaining
                    else:
                        self._pacing.pop(key, None)
        return changed

    def _save_settings(self) -> bool:
        if self._loading_settings:
            return False
        custom = []
        for sid, src in self.sources.items():
            if sid in ('lan-default', 'remote-default') or src.kind in ('easylive', 'p2pa'):
                continue
            # Never persist passwords, tokens, or stream decrypt keys
            custom.append(
                {
                    'source_id': src.source_id,
                    'name': src.name,
                    'kind': src.kind,
                    'host': src.host if src.kind == 'lan' else '',
                    'port': src.port,
                    'url': '' if any(c in src.url for c in '@?#') else src.url,
                    'channel_count': len(src.channels),
                }
            )
        self._collect_pacing()
        payload = {
            'warm_standby': self.standby_action.isChecked(),
            'recorder_pacing': self._pacing,
            'saved_sessions': list(self.saved_sessions),
            'saved_p2pa': self._a_handle,
            'fill_video': self.fill_video,
            'last_grid': self._capture_view(),
            'saved_views': self.saved_views,
            'resume_live': self.resume_check.isChecked(),
            'prefetch': self.prefetch_action.isChecked(),
            'layout_key': self.current_layout.key,
            'grid_size': self.grid_size,
            'stream_mode': self.default_stream,
            'allow_relay': self.relay_check.isChecked(),
            'auto_reconnect': self.reconnect_check.isChecked(),
            'rotate_interval_sec': self.rotate_interval_sec,
            'rotate_scope': self.rotate_scope,
            'rotate_selected_source': self._rotate_selected_key,
            'tour_cameras': self.tour_cameras,
            'rotate_skip_inactive': self.skip_inactive,
            'rotate_fill_grid': self.rotate_fill_grid,
            'source_colors': self.source_colors,
            'rotate_pause_maximized': self.rotate_pause_maximized,
            'custom_sources': custom,
        }
        data = json.dumps(payload, indent=2).encode('utf-8')
        file = QSaveFile(str(SETTINGS_FILE))
        if file.open(QIODevice.WriteOnly) and file.write(data) == len(data) and file.commit():
            return True
        self.hint.setText('Could not save Channel One settings. Check folder permissions.')
        return False

    def _capture_view(self):
        slots = []
        for tile in self.tiles[:self.grid_size]:
            a = tile.assignment
            if a:
                slots.append(dict(source=source_key(a.source_id),
                                  channel=a.channel, stream=AUTO_STREAM if tile.auto_stream else a.stream,
                                  rotation=tile.rotation_deg, live=a.source_id in self.sessions))
            else:
                slots.append(self._pending_slots.get(tile.index))
        return dict(layout=self.current_layout.key, slots=slots, fill=self.fill_video)

    def _build_views_menu(self):
        menu = self.views_menu
        menu.clear()
        menu.addAction('Save current view…', self._save_named_view)
        menu.addAction(self.resume_check)
        if self.saved_views:
            menu.addSeparator()
            for name in sorted(self.saved_views):
                menu.addAction(name, lambda _=False, n=name: self._load_view(self.saved_views[n]))
            remove = menu.addMenu('Delete saved view')
            for name in sorted(self.saved_views):
                remove.addAction(name, lambda _=False, n=name: self._delete_view(n))

    def _save_named_view(self):
        name, ok = QInputDialog.getText(self, 'Save current view', 'View name')
        name = name.strip()
        if ok and name:
            if name in self.saved_views and QMessageBox.question(
                    self, 'Replace saved view?', f'Replace “{name}” with this grid?') != QMessageBox.Yes:
                return
            self.saved_views[name] = self._capture_view()
            if self._save_settings():
                self.hint.setText(f'Saved “{name}”.')

    def _delete_view(self, name):
        self.saved_views.pop(name, None)
        self._save_settings()

    def _load_view(self, view, startup=False):
        spec = resolve_layout(view.get('layout', ''))
        slots = view.get('slots')
        if spec is None or not isinstance(slots, list):
            return
        if not startup:
            self.stop_all()
            for tile in self.tiles:
                tile.clear_slot()
        self._loading_settings = True
        self._pending_slots.clear()
        self.set_grid_layout(spec)
        self.set_video_fill(view.get('fill') is True)
        for idx, slot in enumerate(slots[:self.grid_size]):
            if (isinstance(slot, dict) and isinstance(slot.get('source'), str)
                    and type(slot.get('channel')) is int and slot.get('stream') in (AUTO_STREAM, 0, 1)):
                self._pending_slots[idx] = dict(slot, live=not startup or (
                    self.resume_check.isChecked() and slot.get('live') is True))
        self._loading_settings = False
        self._restore_available()
        if not startup:
            self._save_settings()

    def _restore_available(self):
        if not self._pending_slots or self.closing:
            return
        by_key = {source_key(sid): sid for sid in self.sources}
        resume = False
        for i, slot in list(self._pending_slots.items()):
            sid = by_key.get(slot['source'])
            if not sid or i >= self.grid_size:
                continue
            src = self.sources[sid]
            if slot['channel'] not in dict(src.channels) or (src.kind == 'rtsp' and not src.url):
                continue
            self.assign_tile(i, sid, slot['channel'], slot['stream'], reconcile=False)
            angle = slot.get('rotation')
            self.tiles[i].rotation_deg = angle if angle in (90, 180, 270) else 0
            resume |= slot['live']
        if resume:
            self.connect_all()
        if self._pending_slots:
            self.hint.setText('Some cameras are unavailable. Saved positions will return when their sources sync.')

    def _drop_camera(self, target, source):
        if self.auto_rotate:
            self.set_auto_rotate(False)
        if isinstance(source, VideoTile):
            origin = source.index
            if target == origin or not source.assignment:
                return
            self.tiles[origin], self.tiles[target] = self.tiles[target], self.tiles[origin]
            for idx in (origin, target):
                tile = self.tiles[idx]
                tile.index = idx
                if tile.assignment is None:
                    tile.canvas.setText(f'{idx + 1:02d}')
            pending = self._pending_slots.pop(target, None)
            if pending:
                self._pending_slots[origin] = pending
            self._apply_grid_layout()
            self.quality_timer.start()
        elif isinstance(source, CameraTree) and source.drag_channel:
            self.assign_tile(target, *source.drag_channel, auto_connect=True)
        self._select_tile(target)
        self._save_settings()

    # ---- EasyLive session lifecycle ----

    def _open_p2pa(self):
        if self._a_pending:
            return
        if self.a_client and self.a_client.closed.is_set() and self._a_handle:
            self._restart_p2pa()
            return
        if self.a_client and self.a_client.closed.is_set():
            self._disconnect_p2pa()
        if self.a_client:
            if QMessageBox.question(self, 'Sign out of P2P(A)?',
                    'Disconnect all P2P(A) cameras and sign out of the Easy7 session?') == QMessageBox.Yes:
                self._disconnect_p2pa()
            return
        dialog = QDialog(self)
        dialog.setWindowTitle('Easy7 P2P(A)')
        dialog.setMinimumWidth(430)
        box = QFormLayout(dialog)
        policy = ('Relay allowed. Easy7 may use its cloud relay from the start.'
                  if self.relay_check.isChecked() else
                  'Direct only. Cameras that cannot connect peer to peer will stay offline.')
        note = QLabel(policy + ' Use + EasyLive for a single V3 and A sign-in. '
                      'Keep me signed in saves the account password in macOS Keychain.')
        note.setWordWrap(True)
        note.setObjectName('help')
        box.addRow(note)
        region = QComboBox()
        for country in load_countries():
            region.addItem(country.label, country)
            if country.abbr == 'TH':
                region.setCurrentIndex(region.count()-1)
        box.addRow('Country / Region', region)
        account = QLineEdit()
        account.setPlaceholderText('Email or phone number')
        existing = self.accounts[-1] if self.accounts else None
        if existing:
            account.setText(existing.account)
            for i in range(region.count()):
                if region.itemData(i).abbr == existing.country.abbr:
                    region.setCurrentIndex(i)
                    break
        box.addRow('Account', account)
        password = QLineEdit()
        password.setEchoMode(QLineEdit.Password)
        box.addRow('Password', password)
        remember = QCheckBox('Keep me signed in on this Mac')
        remember.setChecked(True)
        box.addRow(remember)
        button = QPushButton('Sign in and sync P2P(A) cameras')
        button.setObjectName('go')
        button.setEnabled(False)
        def validate():
            button.setEnabled(bool(account.text().strip() and password.text()))
        account.textChanged.connect(validate)
        password.textChanged.connect(validate)
        button.clicked.connect(dialog.accept)
        button.setDefault(True)
        box.addRow(button)
        if dialog.exec() == QDialog.Accepted:
            username, country = account.text().strip(), region.currentData()
            owner = existing if existing and existing.account == username and existing.country.abbr == country.abbr else None
            self._login_p2pa(username, password.text(), country, remember.isChecked(), owner)
        password.clear()
        dialog.deleteLater()

    def _login_p2pa(self, account='', password='', country=None, remember=False, owner=None, *, restore=None):
        if self._a_pending or self.a_client or self.closing:
            return
        self._a_owner = self.saved_sessions.get(restore) if restore else owner
        self._a_restoring = bool(restore)
        self._a_cancelled = False
        self._a_remember = remember
        self._a_restore_failed = False
        pending = self._a_pending = p2pa.Client(direct_only=not self.relay_check.isChecked())
        self.a_btn.setEnabled(False)
        self.a_btn.setText('Connecting to Easy7…')
        self.hint.setText('Syncing P2P(A) recorders…')
        def login():
            client = pending
            save = None
            try:
                login_data = (account, password, country)
                if restore:
                    try:
                        login_data = self.store.load_a(restore)
                    except (OSError, ValueError):
                        raise p2pa.AError('Could not read P2P(A) sign-in. Check Keychain access.') from None
                if not login_data:
                    raise p2pa.AError('Saved P2P(A) sign-in is unavailable. Sign in again.')
                if not client.login(*login_data):
                    raise p2pa.AError('Easy7 returned no P2P(A) devices for this account.')
                if remember and not restore:
                    save = login_data
                error = ''
            except p2pa.AError as exc:
                error = str(exc)
            except Exception:
                error = 'P2P(A) unavailable. Check the Easy7 installation and Rosetta.'
            if error or self.closing or pending.closed.is_set():
                client.close()
                client = None
                save = None
            self.signals.a_signed_in.emit(client, error, save)
        threading.Thread(target=login, daemon=True).start()

    def _on_a_signed_in(self, client, error, save=None):
        cancelled = self._a_cancelled
        restoring = self._a_restoring
        self._a_restoring = self._a_cancelled = False
        self._a_pending = None
        self.a_btn.setEnabled(True)
        self.a_btn.setText('P2P(A) only…')
        if self.closing or cancelled:
            if client:
                client.close()
            if self.closing:
                self.close()
            return
        if not client or client.closed.is_set():
            error = error or 'The P2P(A) helper closed during sign-in.'
        if error:
            if client:
                client.close()
            self._a_restore_failed = bool(self._a_handle)
            self.restore_btn.setVisible(self._a_restore_failed or bool(self._failed_restores))
            self.hint.setText(error)
            self.signals.a_status.emit(self._a_owner, error, True)
            self._a_owner = self.saved_sessions.get(self._a_handle)
            return
        warning = ''
        remember = self._a_remember
        if not restoring and self._a_handle:
            try:
                self._forget_a()
            except OSError:
                warning = ' Could not remove the previous P2P(A) sign-in from Keychain.'
        if save and remember:
            # Use the same random handle in two distinct Keychain items for
            # a paired account, so unchecking Remember can forget both.
            handle = next((h for h, a in self.saved_sessions.items()
                           if a is not None and a is self._a_owner), None) or secrets.token_hex(16)
            try:
                self.store.save_a(handle, *save)
                self._a_handle = handle
                if not self._save_settings():
                    self._forget_a()
                    raise OSError()
            except OSError:
                warning = ' P2P(A) sign-in could not be saved. Check Keychain access.'
        elif restoring and self._a_handle and self._a_owner is None:
            self._a_owner = self.saved_sessions.get(self._a_handle)
        self._a_restore_failed = False
        self.restore_btn.setVisible(bool(self._failed_restores))
        self.a_client = client
        self.a_btn.setText('Sign out of Easy7 P2P(A)')
        for d in client.recorders:
            sid = 'p2pa-' + hashlib.sha256(d.iot_id.encode()).hexdigest()
            d.pacing.restore(self._pacing.get(hashlib.sha256(sid.encode()).hexdigest(), 0))
            self.sources[sid] = SourceSpec(sid, d.name, 'p2pa', a_client=client, a_recorder=d,
                                          channels=[(cam.number, cam.name) for cam in d.cameras])
        self._rebuild_tree()
        self._restore_available()
        count = sum(len(d.cameras) for d in client.recorders)
        msg = f'P2P(A) · {len(client.recorders)} recorders · {count} channels.'
        if client.direct_only:
            msg += ' Direct only.'
        elif not self.relay_check.isChecked():
            msg += ' Sign in again for direct-only playback.'
        else:
            msg += ' Relay possible.'
        self.hint.setText(msg + warning)
        self.signals.a_status.emit(self._a_owner, msg + warning, False)
        if not client.direct_only and not self.relay_check.isChecked() and self._a_handle:
            self._restart_p2pa()
        elif self._a_resume:
            self._a_resume = False
            self.connect_all()
        elif self.live_active:
            self.reconcile_sessions()

    def _forget_a(self):
        self._a_remember = False
        handle, self._a_handle = self._a_handle, None
        self._a_restore_failed = False
        self.restore_btn.setVisible(bool(self._failed_restores))
        if handle:
            self._save_settings()
            self.store.delete_a(handle)

    def _recover_closed_a(self, desired):
        client = self.a_client
        if (not client or not client.closed.is_set() or not self._a_handle or self._a_pending
                or self.closing or not self.live_active or not self.reconnect_check.isChecked()
                or not client.direct_only or self.relay_check.isChecked()
                or time.monotonic() < self._a_recover_after):
            return False
        if not any(self.sources[s].a_client is client for s in desired if s in self.sources):
            return False
        # Avoid a login loop if the local SDK keeps exiting.
        self._a_recover_after = time.monotonic() + 60
        self._restart_p2pa()
        return True

    def _restart_p2pa(self):
        # Preserve slot assignments and the saved login across a policy change.
        if self._a_pending or not self.a_client or not self._a_handle:
            return
        self._collect_pacing()
        self._a_resume = self.live_active
        for sid in [k for k, src in self.sources.items() if src.kind == 'p2pa']:
            self._stop_source(sid)
        self.a_client.close()
        self.a_client = None
        for sid in [k for k, src in self.sources.items() if src.kind == 'p2pa']:
            del self.sources[sid]
        self._rebuild_tree()
        self._login_p2pa(restore=self._a_handle)

    def _disconnect_p2pa(self):
        self._a_resume = False
        if self._a_pending:
            self._a_cancelled = True
            self._a_pending.cancel_login()
        self._a_owner = None
        if self.auto_rotate:
            self.set_auto_rotate(False)
        for sid in [k for k,s in self.sources.items() if s.kind == 'p2pa']:
            self.remove_source(sid)
        if self.a_client:
            self.a_client.close()
            self.a_client = None
        self.a_btn.setText('P2P(A) only…')
        self.hint.setText('Signed out of P2P(A).')
        try:
            self._forget_a()
        except OSError:
            self.hint.setText('Could not remove the P2P(A) sign-in from Keychain. Check Keychain Access.')
        self.reconcile_sessions()

    def _restore_sessions(self):
        if self._a_handle and not self._a_pending and not self.a_client:
            self._login_p2pa(restore=self._a_handle)
        handles = {
            key for key, account in self.saved_sessions.items()
            if key not in self._restoring and (account is None or key in self._failed_restores)
        }
        if not handles:
            return
        self._restoring.update(handles)
        self.restore_btn.hide()
        self.hint.setText('Restoring EasyLive sign-in…')

        def restore(handle):
            account = None
            try:
                account = self.store.load(handle)
                if account is None:
                    result = 'missing'
                else:
                    account.devices = self.easylive_client.list_devices(account)
                    result = 'ready'
            except Exception:
                # A locked Keychain or temporary outage must not erase a saved session.
                result = 'failed'
            if not self.closing:
                self.signals.restored.emit(handle, account, result)

        for handle in handles:
            threading.Thread(target=restore, args=(handle,), daemon=True).start()

    @staticmethod
    def _identity(account: CloudAccount):
        return account.country.abbr, account.user_id or account.account

    def _on_restored(self, handle: str, account: CloudAccount | None, result: str):
        self._restoring.discard(handle)
        if self.closing or handle not in self.saved_sessions:
            return
        self._failed_restores.discard(handle)
        if result == 'missing':
            del self.saved_sessions[handle]
            self._save_settings()
        elif account and any(self._identity(a) == self._identity(account) for a in self.accounts):
            # A fresh interactive login takes priority over an outstanding restore.
            self._forget_session(handle)
        else:
            self.saved_sessions[handle] = account
            if handle == self._a_handle:
                self._a_owner = account
            if result == 'ready' and account:
                self.sync_easylive_account(account)
            else:
                self._failed_restores.add(handle)
        if not self._restoring:
            self.restore_btn.setVisible(bool(self._failed_restores) or self._a_restore_failed)
            if self._failed_restores:
                self.hint.setText('Could not restore an EasyLive session. Retry or sign in again if it expired.')
            elif self.accounts and not self._a_restore_failed:
                self.hint.setText('EasyLive connected. Choose a channel or select a recorder and click Fill grid.')
            elif not self._a_restore_failed:
                self.hint.setText('Sign in to EasyLive to sync your recorders.')

    def _forget_session(self, handle: str) -> bool:
        self.saved_sessions.pop(handle, None)
        self._failed_restores.discard(handle)
        self.restore_btn.setVisible(bool(self._failed_restores) or self._a_restore_failed)
        saved = self._save_settings()
        try:
            self.store.delete(handle)
        except OSError:
            self.hint.setText('Could not delete the saved session from Keychain. Check Keychain Access.')
            return False
        return saved

    def _forget_failed_sessions(self):
        if self._a_restore_failed:
            try:
                self._forget_a()
            except OSError:
                self.hint.setText('Could not remove the P2P(A) sign-in from Keychain.')
        for handle in list(self._failed_restores):
            self._forget_session(handle)

    def _remember_session(self, account: CloudAccount, enabled: bool) -> bool:
        removed = True
        paired_handle = None
        if self._a_owner and self._identity(self._a_owner) == self._identity(account):
            self._a_owner = account
            paired_handle = self._a_handle
        if not enabled and self._a_owner is account:
            try:
                self._forget_a()
            except OSError:
                self.hint.setText('Could not remove the P2P(A) sign-in from Keychain.')
                removed = False
        for handle, previous in list(self.saved_sessions.items()):
            if previous and self._identity(previous) == self._identity(account):
                if previous is account and enabled:
                    return True
                if not self._forget_session(handle):
                    return False
        if not enabled:
            return removed
        handle = paired_handle or secrets.token_hex(16)
        try:
            self.store.save(handle, account)
        except OSError:
            self.hint.setText('Keychain unavailable. This sign-in will only last until you quit.')
            return False
        self.saved_sessions[handle] = account
        if not self._save_settings():
            self._forget_session(handle)
            return False
        return True

    def _signing_out(self, account: CloudAccount):
        if self._a_owner is account:
            self._disconnect_p2pa()
        self._remember_session(account, False)
        self.accounts = [a for a in self.accounts if a is not account]
        for sid in [k for k, v in self.sources.items() if v.cloud_account is account]:
            self.remove_source(sid)

    # ---- Source management ----

    def add_source(self, source: SourceSpec, save: bool = True) -> None:
        self.sources[source.source_id] = source
        self._rebuild_tree()
        if save:
            self._save_settings()

    def remove_source(self, source_id: str) -> None:
        if source_id not in self.sources:
            return
        for tile in self.tiles:
            if tile.assignment and tile.assignment.source_id == source_id:
                tile.clear_slot()
        self._collect_pacing()
        self._stop_source(source_id)
        del self.sources[source_id]
        self.source_status.pop(source_id, None)
        self.source_transport.pop(source_id, None)
        self._rebuild_tree()
        self._save_settings()
        self._update_badge()

    def sync_easylive_account(self, account: CloudAccount, extra_sn: str = '', decrypt_key: str = '') -> list[SourceSpec]:
        if account not in self.accounts:
            self.accounts.append(account)
        added: list[SourceSpec] = []
        seen_sns: set[str] = set()
        for dev in account.devices:
            seen_sns.add(dev.sn)
            sid = f'easylive-{dev.sn}'
            spec = SourceSpec(
                source_id=sid,
                name=dev.name or dev.sn,
                kind='easylive',
                cloud_account=account,
                device_sn=dev.sn,
                decrypt_key=decrypt_key,
                channels=dev.resolved_channels(),
            )
            self.sources[sid] = spec
            added.append(spec)
        if extra_sn and extra_sn not in seen_sns:
            sid = f'easylive-{extra_sn}'
            spec = SourceSpec(
                source_id=sid,
                name=f'EasyLive {extra_sn}',
                kind='easylive',
                cloud_account=account,
                device_sn=extra_sn,
                decrypt_key=decrypt_key,
                channels=[(i, f'Channel {i:02d}') for i in range(1, 21)],
            )
            self.sources[sid] = spec
            added.append(spec)
        self._rebuild_tree()
        self._restore_available()
        return added

    def open_easylive_dialog(self, account: CloudAccount | None = None) -> None:
        existing = account if isinstance(account, CloudAccount) else (self.accounts[-1] if self.accounts else None)
        key = next((s.decrypt_key for s in self.sources.values()
                    if existing and s.cloud_account is existing and s.decrypt_key), '')
        dlg = EasyLiveDialog(self, account=existing, decrypt_key=key, client=self.easylive_client)
        if self.a_client or self._a_pending:
            dlg.include_a.setChecked(False)
            dlg.include_a.hide()
        if existing:
            dlg.remember_check.setChecked(any(a is existing for a in self.saved_sessions.values()))

        def remember(account, enabled):
            # Register immediately, even if the dialog stays open to add another account.
            if account not in self.accounts:
                for other in list(self.accounts):
                    if self._identity(other) == self._identity(account):
                        self._signing_out(other)
                        other.clear()
                self.sync_easylive_account(account)
            if not self._remember_session(account, enabled):
                dlg.remember_check.setChecked(False)
                dlg._on_failed(self.hint.text())

        dlg.remember_changed.connect(remember)
        dlg.connect_a = self._login_p2pa
        self.signals.a_status.connect(dlg._a_status)
        dlg.signing_out.connect(self._signing_out)
        dlg.exec()
        dlg.deleteLater()
        if dlg.account and dlg.account.authenticated:
            added = self.sync_easylive_account(dlg.account, extra_sn=dlg.selected_sn, decrypt_key=dlg.decrypt_key)
            if self._a_owner is dlg.account or dlg.feedback.objectName() == 'err':
                if dlg.feedback.text():
                    self.hint.setText(dlg.feedback.text())
            else:
                self.hint.setText(f'Synced {len(added)} V3 recorders. Click a channel or Fill grid.')
            if dlg.use_easylive_mode and added:
                target = added[0]
                if dlg.selected_sn:
                    target = next((s for s in added if s.device_sn == dlg.selected_sn), target)
                self.fill_grid_from_source(target.source_id, start_ch=1, auto_connect=True)

    def open_add_source_dialog(self) -> None:
        dlg = AddSourceDialog(self)
        if dlg.exec() == QDialog.Accepted and dlg.created_source is not None:
            src = dlg.created_source
            self.add_source(src)
            self.hint.setText(f'Added source "{src.name}" ({len(src.channels)} ch). Click a channel to add it to the grid.')

    # ---- Sidebar tree ----

    def source_color(self, sid: str) -> str:
        key = source_key(sid)
        if key not in self.source_colors:
            palette = list(SOURCE_COLORS.values())
            used = list(self.source_colors.values())
            self.source_colors[key] = min(palette, key=used.count)
        return self.source_colors[key]

    def _set_source_color(self, sid: str, color: str | None):
        key = source_key(sid)
        if color is None:
            self.source_colors.pop(key, None)
        elif QColor.isValidColorName(color):
            self.source_colors[key] = QColor(color).name()
        else:
            return
        value = self.source_color(sid)
        for tile in self.tiles:
            if tile.assignment and tile.assignment.source_id == sid:
                tile.set_source_color(value)
        for i in range(self.tree.topLevelItemCount()):
            item = self.tree.topLevelItem(i)
            if item.data(0, Qt.UserRole) == sid:
                item.setIcon(0, color_icon(value))
        self._save_settings()

    def _choose_source_color(self, sid: str):
        color = QColorDialog.getColor(QColor(self.source_color(sid)), self, 'Source color')
        if color.isValid():
            self._set_source_color(sid, color.name())

    def _rebuild_tree(self) -> None:
        self.empty_sources.setVisible(not self.sources)
        for button in (self.add_grid_btn, self.fill_btn, self.test_btn, self.clear_grid_btn, self.filter_edit):
            button.setEnabled(bool(self.sources))
        selected = self._selected_tree_target()
        if not selected[0] and self.rotate_scope == 'selected' and self._rotate_selected_key:
            selected = next(((sid, 0) for sid in self.sources if source_key(sid) == self._rotate_selected_key), selected)
        scroll = self.tree.verticalScrollBar().value()
        expanded = {}
        for i in range(self.tree.topLevelItemCount()):
            it = self.tree.topLevelItem(i)
            expanded[it.data(0, Qt.UserRole)] = it.isExpanded()
        self.tree.clear()
        tag_map = {'easylive': 'CLOUD', 'p2pa':'P2P(A)', 'lan': 'LAN', 'remote': 'VPS', 'rtsp': 'RTSP'}
        for sid, src in self.sources.items():
            transport = self.source_transport.get(sid, '')
            if transport == 'SDK':
                transport = 'RELAY POSSIBLE'
            state = f' [{transport}]' if transport else (' [LIVE]' if sid in self.sessions else '')
            top_item = QTreeWidgetItem([f'[{tag_map.get(src.kind, src.kind.upper())}] {src.name}{state}'])
            top_item.setIcon(0, color_icon(self.source_color(sid)))
            top_item.setData(0, Qt.UserRole, sid)
            top_item.setData(0, Qt.UserRole + 1, 0)
            current = top_item if selected == (sid, 0) else None
            for ch, cap in src.channels:
                child = QTreeWidgetItem([f'Ch {ch:02d}  {cap}' if cap != f'Channel {ch:02d}' else f'Channel {ch:02d}'])
                child.setData(0, Qt.UserRole, sid)
                child.setData(0, Qt.UserRole + 1, ch)
                top_item.addChild(child)
                if selected == (sid, ch):
                    current = child
            self.tree.addTopLevelItem(top_item)
            top_item.setExpanded(expanded.get(sid, src.kind in ('easylive', 'p2pa') or len(self.sources) <= 3))
            if current is not None:
                self.tree.setCurrentItem(current)
        self._filter_tree(self.filter_edit.text())
        self.tree.verticalScrollBar().setValue(scroll)

    def _filter_tree(self, text: str) -> None:
        needle = text.strip().lower()
        for i in range(self.tree.topLevelItemCount()):
            top = self.tree.topLevelItem(i)
            top_match = needle in top.text(0).lower()
            any_child = False
            for j in range(top.childCount()):
                ch_item = top.child(j)
                match = not needle or top_match or needle in ch_item.text(0).lower()
                ch_item.setHidden(not match)
                if match:
                    any_child = True
            top.setHidden(bool(needle) and not top_match and not any_child)

    def _selected_tree_target(self) -> tuple[str | None, int]:
        item = self.tree.currentItem()
        if item is None:
            return None, 0
        sid = item.data(0, Qt.UserRole)
        ch = int(item.data(0, Qt.UserRole + 1) or 0)
        return (str(sid) if sid else None), ch

    def _on_tree_clicked(self, item: QTreeWidgetItem, _col: int) -> None:
        sid = item.data(0, Qt.UserRole)
        ch = int(item.data(0, Qt.UserRole + 1) or 0)
        if sid and ch >= 1:
            self.assign_tile(self.selected_tile, str(sid), ch, self.default_stream, auto_connect=True)

    def _on_tree_double_clicked(self, item: QTreeWidgetItem, _col: int) -> None:
        sid = item.data(0, Qt.UserRole)
        ch = int(item.data(0, Qt.UserRole + 1) or 0)
        if not sid:
            return
        if ch >= 1:
            self.add_channel_to_grid(str(sid), ch, self.default_stream, auto_connect=True)
        else:
            self.fill_grid_from_source(str(sid), start_ch=1, auto_connect=True)

    def _add_selected_tree_to_grid(self) -> None:
        sid, ch = self._selected_tree_target()
        if not sid:
            self.hint.setText('Select a source or channel in the sidebar first.')
            return
        self.add_channel_to_grid(sid, ch or 1, self.default_stream, auto_connect=True)

    def _fill_from_selected_tree(self) -> None:
        sid, ch = self._selected_tree_target()
        if not sid:
            self.hint.setText('Select a source in the sidebar to fill the grid.')
            return
        self.fill_grid_from_source(sid, start_ch=ch or 1, auto_connect=True)

    def _on_tree_menu(self, pos) -> None:
        item = self.tree.itemAt(pos)
        if item is None:
            return
        self.tree.setCurrentItem(item)
        sid = str(item.data(0, Qt.UserRole) or '')
        ch = int(item.data(0, Qt.UserRole + 1) or 0)
        if sid not in self.sources:
            return
        src = self.sources[sid]
        menu = QMenu(self)
        if ch >= 1:
            a1 = menu.addAction(f'Assign Ch {ch:02d} to Selected Tile')
            a1.triggered.connect(lambda: self.assign_tile(self.selected_tile, sid, ch, self.default_stream, auto_connect=True))
            a2 = menu.addAction(f'Add Ch {ch:02d} to Next Empty Grid Tile')
            a2.triggered.connect(lambda: self.add_channel_to_grid(sid, ch, self.default_stream, auto_connect=True))
            menu.addSeparator()
        a_fill = menu.addAction('Fill Grid from This Source')
        a_fill.triggered.connect(lambda: self.fill_grid_from_source(sid, start_ch=ch or 1, auto_connect=True))
        colors = menu.addMenu(color_icon(self.source_color(sid)), 'Source color')
        for name, value in SOURCE_COLORS.items():
            action = colors.addAction(color_icon(value), name)
            action.triggered.connect(lambda _=False, c=value: self._set_source_color(sid, c))
        colors.addSeparator()
        colors.addAction('Custom color…', lambda: self._choose_source_color(sid))
        colors.addAction('Automatic color', lambda: self._set_source_color(sid, None))
        a_test = menu.addAction('Test Source Login')
        a_test.triggered.connect(lambda: self.test_source(sid))
        if src.kind == 'easylive' and src.cloud_account is not None:
            a_acct = menu.addAction('Manage EasyLive Account')
            a_acct.triggered.connect(lambda: self.open_easylive_dialog(src.cloud_account))
        if sid in self.sessions:
            a_stop = menu.addAction('Disconnect Source')
            a_stop.triggered.connect(lambda: self._stop_source(sid))
        menu.addSeparator()
        a_del = menu.addAction('Remove Source')
        a_del.triggered.connect(lambda: self.remove_source(sid))
        menu.exec(self.tree.mapToGlobal(pos))

    # ---- Grid layout & assignment ----

    def set_video_fill(self, fill: bool) -> None:
        self.fill_video = fill
        self.video_fill_btn.setChecked(fill)
        self.fit_btn.setChecked(not fill)
        for tile in self.tiles:
            tile.canvas.fill = fill
            tile.canvas.update()
        self._save_settings()

    def _ensure_tiles(self, count: int) -> None:
        while len(self.tiles) < count:
            idx = len(self.tiles)
            tile = VideoTile(idx, self.grid_host)
            tile.canvas.fill = self.fill_video
            tile.selected.connect(self._select_tile)
            tile.maximize_requested.connect(self.toggle_maximize)
            tile.stream_toggled.connect(self._toggle_tile_stream)
            tile.auto_requested.connect(self._toggle_tile_auto)
            tile.resized.connect(self.quality_timer.start)
            tile.dropped.connect(self._drop_camera)
            tile.clear_requested.connect(self.clear_tile)
            tile.snapshot_requested.connect(self._snapshot_tile)
            tile.record_toggled.connect(self._toggle_record_tile)
            tile.recording_result.connect(self._recording_result)
            tile.setVisible(False)
            self.tiles.append(tile)

    def set_grid_layout(self, spec_or_key: GridLayoutSpec | str | int) -> None:
        spec = resolve_layout(spec_or_key)
        if spec is None:
            return
        self.maximized_tile = None
        if self.auto_rotate:
            self._start_rotate_timer()
        self.current_layout = spec
        for tile in self.tiles[spec.count:self.grid_size]:
            tile.stop_recording()
        self.grid_size = spec.count
        self._ensure_tiles(self.grid_size)
        self._apply_grid_layout()
        if self.selected_tile >= self.grid_size:
            self._select_tile(0)
        if self.auto_rotate and self.rotate_scope in ('selected', 'custom'):
            self._show_playlist_page(self._rotation_pool())
        elif self.auto_rotate and self.rotate_fill_grid:
            self._rotation_tail = None
            self._fill_rotation_gaps(self._rotation_pool())
        self._save_settings()
        if self.live_active:
            self.reconcile_sessions()

    def set_grid_size(self, count: int) -> None:
        self.set_grid_layout(int(count))

    def open_custom_grid_dialog(self) -> None:
        dlg = CustomGridDialog(self.current_layout.cols, self.current_layout.rows, self)
        if dlg.exec() == QDialog.Accepted and dlg.layout_spec is not None:
            self.set_grid_layout(dlg.layout_spec)

    def _apply_grid_layout(self) -> None:
        self._ensure_tiles(self.current_layout.count)
        while self.grid_layout.count():
            self.grid_layout.takeAt(0)
        for key, btn in self.layout_btns.items():
            btn.blockSignals(True)
            btn.setChecked(self.maximized_tile is None and self.current_layout.key == key)
            btn.blockSignals(False)

        if self.current_layout.key in self.layout_btns:
            self.more_layouts_btn.setText('Layouts')
        else:
            self.more_layouts_btn.setText(f'{self.current_layout.key}')

        self._max_grid_rows = max(self._max_grid_rows, self.current_layout.rows)
        self._max_grid_cols = max(self._max_grid_cols, self.current_layout.cols)

        if self.maximized_tile is not None:
            for idx, tile in enumerate(self.tiles):
                tile.setVisible(idx == self.maximized_tile)
            self.grid_layout.addWidget(self.tiles[self.maximized_tile], 0, 0)
            for r in range(self._max_grid_rows):
                self.grid_layout.setRowStretch(r, 1 if r == 0 else 0)
            for c in range(self._max_grid_cols):
                self.grid_layout.setColumnStretch(c, 1 if c == 0 else 0)
            return

        cells = self.current_layout.cells
        for idx, tile in enumerate(self.tiles):
            if idx < len(cells):
                r, c, rs, cs = cells[idx]
                self.grid_layout.addWidget(tile, r, c, rs, cs)
                tile.setVisible(True)
            else:
                tile.setVisible(False)
        for r in range(self._max_grid_rows):
            self.grid_layout.setRowStretch(r, 1 if r < self.current_layout.rows else 0)
        for c in range(self._max_grid_cols):
            self.grid_layout.setColumnStretch(c, 1 if c < self.current_layout.cols else 0)

    def _select_tile(self, idx: int) -> None:
        limit = max(0, len(self.tiles) - 1)
        self.selected_tile = max(0, min(limit, idx))
        for i, tile in enumerate(self.tiles):
            tile.set_selected(i == self.selected_tile)

    def toggle_maximize(self, idx: int) -> None:
        self._drop_prefetch()
        if self.maximized_tile == idx:
            self.maximized_tile = None
        else:
            self.maximized_tile = idx
        self._apply_grid_layout()
        self.quality_timer.start()
        if self.live_active:
            self.reconcile_sessions()
        if self.auto_rotate and (self.maximized_tile is None or not self.rotate_pause_maximized):
            self._start_rotate_timer()

    def assign_tile(
        self,
        tile_idx: int,
        source_id: str,
        channel: int,
        stream: int | None = None,
        reconcile: bool = True,
        auto_connect: bool = False,
    ) -> None:
        src = self.sources.get(source_id)
        if src is None or tile_idx < 0:
            return
        if self.auto_rotate and auto_connect:
            self.set_auto_rotate(False)
        self._pending_slots.pop(tile_idx, None)
        self._ensure_tiles(tile_idx + 1)
        st = self.default_stream if stream is None else int(stream)
        tile = self.tiles[tile_idx]
        tile.auto_stream = st == AUTO_STREAM and src.kind != 'rtsp'
        if st == AUTO_STREAM:
            st = self._auto_stream_for(tile, source_id, int(channel)) if tile.auto_stream else 1
        self._park_camera(tile)
        tile.assign(src, int(channel), st)
        saved = self._standby.pop((source_id, int(channel)), None)
        if saved and saved.stream == st and saved.expires > time.monotonic() and source_id in self.sessions:
            tile.decoder = saved.decoder
            received, frame = saved.preview
            if time.monotonic() - received < ROTATE_FRAME_GRACE:
                tile._frame_times.append(received)
                tile.pending_image = frame
                tile.paint_pending()
        tile.set_source_color(self.source_color(source_id))
        self._update_quality_label(tile)
        if source_id in self.source_transport:
            self.tiles[tile_idx].set_transport(self.source_transport[source_id])
        if auto_connect:
            self.live_active = True
            self.go.setText('Stop all')
        if reconcile and self.live_active:
            self.reconcile_sessions()

    def add_channel_to_grid(
        self,
        source_id: str,
        channel: int,
        stream: int | None = None,
        auto_connect: bool = False,
    ) -> int:
        """Place (source_id, channel) into the next empty visible tile, auto-expanding grid if full."""
        # If already shown in a visible tile, just select it
        for i in range(self.grid_size):
            a = self.tiles[i].assignment
            if a and a.source_id == source_id and a.channel == channel:
                self._select_tile(i)
                if auto_connect:
                    self.live_active = True
                    self.go.setText('Stop all')
                    self.reconcile_sessions()
                return i

        # Find first empty slot in current grid
        target = next((i for i in range(self.grid_size) if self.tiles[i].assignment is None), None)
        if target is None:
            # Auto-expand grid smoothly through non-square & square sizes: 1 -> 4 -> 6 -> 9 -> 12 -> 16 -> 20 -> 25
            progression = [1, 2, 4, 6, 8, 9, 12, 16, 20, 25]
            next_size = next((n for n in progression if n > self.grid_size), None)
            if next_size is not None:
                old = self.grid_size
                self.set_grid_size(next_size)
                target = old
            else:
                target = self.selected_tile

        self.assign_tile(target, source_id, channel, stream, reconcile=True, auto_connect=auto_connect)
        self._select_tile(target)
        return target

    def fill_grid_from_source(
        self,
        source_id: str,
        start_ch: int = 1,
        auto_connect: bool = False,
    ) -> None:
        src = self.sources.get(source_id)
        if src is None:
            return
        self._last_fill_source_id = source_id
        if self.auto_rotate and auto_connect:
            self.set_auto_rotate(False)
        self.page_start_channel = max(1, int(start_ch))
        chs = [c for c, _ in src.channels if c >= self.page_start_channel]
        if not chs:
            chs = [c for c, _ in src.channels]
            self.page_start_channel = chs[0] if chs else 1
        for i in range(self.grid_size):
            if i < len(chs):
                self.assign_tile(i, source_id, chs[i], self.default_stream, reconcile=False)
            else:
                self._park_camera(self.tiles[i])
                self.tiles[i].clear_slot()
        if auto_connect:
            self.live_active = True
            self.go.setText('Stop all')
        if self.live_active:
            self.reconcile_sessions()

    def step_page(self, delta: int) -> None:
        if self.auto_rotate:
            pool = self._rotation_pool()
            if len(pool) > self.grid_size:
                if self.rotate_fill_grid:
                    start = (self.rotate_offset + delta * self.grid_size) % len(pool)
                else:
                    pages = (len(pool) + self.grid_size - 1) // self.grid_size
                    start = ((self.rotate_offset // self.grid_size + delta) % pages) * self.grid_size
                self._show_playlist_page(pool, start)
                self._start_rotate_timer()
            return
        sid = self._last_fill_source_id
        if not sid or sid not in self.sources:
            a = self.tiles[self.selected_tile].assignment
            sid = a.source_id if a else next(iter(self.sources), None)
        if not sid:
            return
        src = self.sources[sid]
        max_ch = max((c for c, _ in src.channels), default=1)
        new_start = self.page_start_channel + delta * self.grid_size
        if new_start < 1:
            new_start = 1
        elif new_start > max_ch:
            new_start = max(1, max_ch - self.grid_size + 1)
        self.fill_grid_from_source(sid, start_ch=new_start, auto_connect=self.live_active)

    # ---- Grid auto-rotate (patrol tour) ----

    def _choose_rotation_cameras(self):
        if not self.sources:
            self.hint.setText('Add a source before choosing cameras for rotation.')
            return
        dialog = RotationCameraDialog(self)
        if dialog.exec() == QDialog.Accepted:
            # Sources still syncing were not editable in this dialog.
            for key, channels in dialog.selection().items():
                if channels:
                    self.tour_cameras[key] = channels
                else:
                    self.tour_cameras.pop(key, None)
            self.set_rotate_scope('custom')
        dialog.deleteLater()

    def _rotation_selection_changed(self, item, _previous):
        if self.rotate_scope == 'selected' and item is not None:
            sid = item.data(0, Qt.UserRole)
            if sid in self.sources and source_key(sid) != self._rotate_selected_key:
                self.set_rotate_scope('selected')

    def _show_playlist_page(self, pool, start=0):
        self.rotate_offset = start
        page = pool[start:start + self.grid_size]
        if self.rotate_fill_grid and pool:
            page = [pool[(start + i) % len(pool)] for i in range(self.grid_size)]
        self._show_rotation_page(page)

    def _capture_rotate_sources(self) -> list[str]:
        seen: list[str] = []
        for i in range(self.grid_size):
            a = self.tiles[i].assignment
            if a and a.source_id in self.sources and a.source_id not in seen:
                seen.append(a.source_id)
        if not seen:
            sid = self._last_fill_source_id
            if not sid or sid not in self.sources:
                sid, _ = self._selected_tree_target()
            if not sid or sid not in self.sources:
                sid = next(iter(self.sources), None)
            if sid:
                seen.append(sid)
        return seen

    def _a_blocked(self, src):
        return src.kind == 'p2pa' and (not src.a_client or not src.a_client.can_play(self.relay_check.isChecked()))

    def _rotation_pool(self) -> list[tuple[str, int]]:
        if self.rotate_scope == 'active':
            sids = [s for s in getattr(self, '_rotate_sources', []) if s in self.sources]
            if not sids:
                sids = self._capture_rotate_sources()
                self._rotate_sources = sids
        elif self.rotate_scope == 'selected':
            sids = [sid for sid in self.sources if source_key(sid) == self._rotate_selected_key]
        else:
            sids = self.sources
        pool: list[tuple[str, int]] = []
        now = time.monotonic()
        for sid in sids:
            if self._a_blocked(self.sources[sid]):
                continue
            if self.skip_inactive and self._source_skip_until.get(sid, 0) > now:
                continue
            src = self.sources[sid]
            chosen = set(self.tour_cameras.get(source_key(sid), ())) if self.rotate_scope == 'custom' else None
            for ch, _ in src.channels:
                if chosen is not None and ch not in chosen:
                    continue
                # In Auto, an unavailable main feed gets a substream trial first.
                stream = 1 if self.default_stream == AUTO_STREAM or src.kind == 'rtsp' else self.default_stream
                if self.skip_inactive and self._skip_until.get((sid, ch, stream), 0) > now:
                    continue
                pool.append((sid, ch))
        return pool

    def set_rotate_fill_grid(self, enabled: bool):
        if self.rotate_fill_grid == enabled:
            return
        self.rotate_fill_grid = enabled
        self._rotate_fill_act.setChecked(enabled)
        if enabled and self.auto_rotate:
            pool = self._rotation_pool()
            self._rotation_tail = None
            self._fill_rotation_gaps(pool)
            self._ensure_rotation_live(pool)
        elif self.auto_rotate and self.rotate_scope in ('selected', 'custom'):
            pool = self._rotation_pool()
            if pool:
                self._show_playlist_page(pool, self.rotate_offset % len(pool))
        if self.auto_rotate:
            self._start_rotate_timer()
        self._save_settings()

    def _next_rotation_offset(self, pool: list[tuple[str, int]]) -> int:
        if self._rotation_tail in pool:
            return (pool.index(self._rotation_tail) + 1) % len(pool)
        for tile in reversed(self.tiles[:self.grid_size]):
            a = tile.assignment
            if a and (a.source_id, a.channel) in pool:
                return (pool.index((a.source_id, a.channel)) + 1) % len(pool)
        return 0

    def _fill_rotation_gaps(self, pool: list[tuple[str, int]]) -> bool:
        if not pool:
            return False
        empty, repeats = [], []
        visible = set()
        for tile in self.tiles[:self.grid_size]:
            a = tile.assignment
            if not a:
                empty.append(tile.index)
            elif (a.source_id, a.channel) in visible:
                repeats.append(tile.index)
            else:
                visible.add((a.source_id, a.channel))
        # Give recovered cameras priority over placeholders from a small pool.
        extra = len(set(pool) - visible) - len(empty)
        if extra > 0:
            empty.extend(repeats[:extra])
        if not empty:
            return False
        start = self._next_rotation_offset(pool)
        ordered = pool[start:] + pool[:start]
        unused = [p for p in ordered if p not in visible]
        repeat_at = (ordered.index(unused[-1]) + 1) if unused else 0
        for n, idx in enumerate(empty):
            pair = unused[n] if n < len(unused) else ordered[(repeat_at + n - len(unused)) % len(ordered)]
            self.assign_tile(idx, *pair, reconcile=False)
            self._rotation_tail = pair
        if self.live_active:
            self.reconcile_sessions()
        return True

    def set_skip_inactive(self, enabled: bool) -> None:
        if self.skip_inactive == enabled:
            return
        self.skip_inactive = enabled
        self.skip_check.setChecked(enabled)
        self._skip_inactive_act.setChecked(enabled)
        self._skip_until.clear()
        self._source_skip_until.clear()
        if self.auto_rotate:
            if enabled:
                self._ensure_rotation_live(self._rotation_pool())
            elif self.live_active and not self._desired_channels_by_source():
                self._show_rotation_page(self._rotation_pool()[:self.grid_size])
            self._start_rotate_timer()
        self._save_settings()

    def _ensure_rotation_live(self, pool: list[tuple[str, int]]):
        if not pool or self.live_active:
            return
        if self.rotate_fill_grid:
            self._fill_rotation_gaps(pool)
        if not self._desired_channels_by_source():
            self._show_rotation_page(pool[:self.grid_size])
        self.connect_all()

    def _prefetch_changed(self, enabled):
        if self._loading_settings:
            return
        if not enabled:
            self._drop_prefetch()
        elif self.auto_rotate:
            self._schedule_prefetch()
        self._save_settings()

    def _drop_prefetch(self, reconcile=True):
        self.prefetch_timer.stop()
        active = bool(self._prefetch)
        self._prefetch.clear()
        self._previews.clear()
        if active and reconcile and self.live_active and not self.closing:
            self.reconcile_sessions()

    def _schedule_prefetch(self):
        if self.auto_rotate and self.prefetch_action.isChecked():
            lead = min(3.0, self.rotate_interval_sec / 2)
            self.prefetch_timer.start(max(1, int((self._rotate_due - time.monotonic() - lead) * 1000)))

    def _next_page(self, pool):
        if len(pool) <= self.grid_size:
            return 0, []
        start = self.rotate_offset + self.grid_size
        if self.rotate_fill_grid:
            start = self._next_rotation_offset(pool)
            return start, [pool[(start + i) % len(pool)] for i in range(self.grid_size)]
        if self.skip_inactive:
            shown = {(a.source_id, a.channel) for t in self.tiles[:self.grid_size] if (a := t.assignment)}
            start = max((i+1 for i, pair in enumerate(pool) if pair in shown), default=0)
        if start >= len(pool):
            start = 0
        return start, pool[start:start+self.grid_size]

    def _prepare_next_page(self):
        if not (self.auto_rotate and self.live_active and self.prefetch_action.isChecked()):
            return
        if self.rotate_pause_maximized and self.maximized_tile is not None:
            return
        _, page = self._next_page(self._rotation_pool())
        if not page:
            self._drop_prefetch()
            return
        self._drop_prefetch(reconcile=False)
        current = self._desired_channels_by_source()
        for idx, (sid, channel) in enumerate(page):
            saved = self._standby.pop((sid, channel), None)
            if not saved and any(c == channel for c, _ in current.get(sid, [])):
                continue
            stream = self.default_stream
            if self.sources[sid].kind == 'rtsp':
                stream = 1
            elif stream == AUTO_STREAM:
                stream = self._auto_stream_for(self.tiles[idx], sid, channel)
            key = (sid, channel, stream)
            # The standby deadline may fall between prefetch and page change.
            if saved and saved.stream == stream:
                self._prefetch[key] = saved.decoder
                self._previews[key] = saved.preview
            else:
                self._prefetch[key] = Decoder()
        self.reconcile_sessions()

    def _start_rotate_timer(self):
        self._drop_prefetch()
        self._rotate_due = time.monotonic() + self.rotate_interval_sec
        self._schedule_prefetch()
        self.rotate_timer.start(1000 if self.skip_inactive else self.rotate_interval_sec * 1000)

    def _rotation_tick(self):
        if not self.auto_rotate or (self.rotate_pause_maximized and self.maximized_tile is not None):
            return
        if self.skip_inactive:
            now = time.monotonic()
            if not self.live_active:
                self._ensure_rotation_live(self._rotation_pool())
            if self.live_active and self._check_rotation_streams(now):
                return
            if now < self._rotate_due:
                return
            self._rotate_due = now + self.rotate_interval_sec
        self.rotate_step()
        self._rotate_due = time.monotonic() + self.rotate_interval_sec
        self._schedule_prefetch()

    def _check_rotation_streams(self, now: float) -> bool:
        """Backfill failed slots in place. Hold the page while new feeds are starting."""
        waiting = False
        fallback = False
        empty = []
        visible = set()
        skipped = 0
        # Later cameras in a paced A grid have not had a full startup window
        # when the first camera's frame grace expires.
        startup_delay = {
            (sid, ch): index * recorder.pacing.interval
            for sid, channels in self._desired_channels_by_source().items()
            if (recorder := self.sources[sid].a_recorder) is not None
            for index, (ch, _) in enumerate(channels)
        }
        for tile in self.tiles[:self.grid_size]:
            a = tile.assignment
            if a is None:
                empty.append(tile.index)
                continue
            sid, ch = a.source_id, a.channel
            key = (sid, ch, a.stream)
            session = self.sessions.get(sid)
            ready = session.stream_ready_at if session else None
            last = tile.last_frame_at
            delay = startup_delay.get((sid, ch), 0) if last is None else 0
            if last is not None and now - last < ROTATE_FRAME_GRACE:
                self._skip_until.pop(key, None)
                self._source_skip_until.pop(sid, None)
            elif session is None or session.retrying:
                self._source_skip_until[sid] = now + ROTATE_RETRY
            elif ready is None:
                if now - tile.stream_started_at < ROTATE_CONNECT_GRACE + delay:
                    waiting = True
                    visible.add((sid, ch))
                    continue
                self._source_skip_until[sid] = now + ROTATE_RETRY
            elif now - max(tile.stream_started_at, ready) < ROTATE_FRAME_GRACE + delay:
                waiting = True
                visible.add((sid, ch))
                continue
            else:
                # No decoded frames on this stream. Other channels may still be healthy.
                self._skip_until[key] = now + ROTATE_RETRY
                if tile.auto_stream and a.stream == 0:
                    self._set_tile_quality(tile, 1)
                    fallback = waiting = True
                    visible.add((sid, ch))
                    continue
            if self._source_skip_until.get(sid, 0) > now or self._skip_until.get(key, 0) > now:
                tile.clear_slot()
                empty.append(tile.index)
                skipped += 1
            else:
                visible.add((sid, ch))

        if not empty:
            if fallback:
                self.reconcile_sessions()
            return waiting
        pool = self._rotation_pool()
        if self.rotate_fill_grid and self._fill_rotation_gaps(pool):
            self._start_rotate_timer()
            return True
        # Keep working tiles and advance past the last visible camera. Don't repeat
        # the first page to pad a short final page.
        start = max((i + 1 for i, pair in enumerate(pool) if pair in visible), default=0)
        candidates = pool[start:] if len(pool) > self.grid_size else [p for p in pool if p not in visible]
        replacements = list(zip(empty, candidates))
        for idx, (sid, ch) in replacements:
            self.assign_tile(idx, sid, ch, reconcile=False)
        if skipped or replacements or fallback:
            self.reconcile_sessions()
            if replacements:
                self._start_rotate_timer()
            elif skipped:
                self._drop_prefetch()
                self._schedule_prefetch()
            if not pool:
                self.hint.setText('No active cameras. Rotation will retry automatically.')
            elif skipped:
                self.hint.setText(f'Rotation skipped {skipped} inactive feed(s). Retrying in 1 minute.')
        return waiting or bool(replacements) or not pool

    def _toggle_rotation(self, enabled: bool):
        self.set_auto_rotate(enabled)
        if self.auto_rotate:
            self._ensure_rotation_live(self._rotation_pool())

    def set_auto_rotate(self, enabled: bool, *, reset_page: bool = False) -> None:
        self.auto_rotate = bool(enabled)
        self.rotate_btn.blockSignals(True)
        self.rotate_btn.setChecked(self.auto_rotate)
        self.rotate_btn.blockSignals(False)
        if self.auto_rotate:
            self._rotate_sources = self._capture_rotate_sources()
            pool = self._rotation_pool()
            first = self.tiles[0].assignment if self.tiles else None
            self._rotation_tail = None
            if reset_page or self.rotate_scope in ('selected', 'custom'):
                if not pool:
                    self.set_auto_rotate(False)
                    self.hint.setText('Select an available source in the sidebar.' if self.rotate_scope == 'selected'
                                      else 'Choose at least one available camera for rotation.')
                    return
                # Replace unrelated assignments immediately, even for a single short page.
                self._show_playlist_page(pool)
            elif first and (first.source_id, first.channel) in pool:
                self.rotate_offset = pool.index((first.source_id, first.channel))
            else:
                self.rotate_offset = 0
            if self.rotate_fill_grid:
                self._fill_rotation_gaps(pool)
            if self.skip_inactive or self.rotate_fill_grid:
                self._ensure_rotation_live(pool)
            self._start_rotate_timer()
            self.rotate_btn.setText('Rotating')
            scope_lbl = ROTATION_SCOPES[self.rotate_scope].lower()
            self.hint.setText(f'Auto-rotate ON: cycling {len(pool)} channels ({scope_lbl}) every {self.rotate_interval_sec}s.')
        else:
            self.rotate_timer.stop()
            self._drop_prefetch()
            self._skip_until.clear()
            self._source_skip_until.clear()
            if not self.sessions:
                self.live_active = False
                self.go.setText('Connect')
            self.rotate_btn.setText('Rotate')
            self.hint.setText('Auto-rotate paused.')

    def set_rotate_interval(self, seconds: int, save: bool = True) -> None:
        sec = max(2, min(600, int(seconds)))
        self.rotate_interval_sec = sec
        self.rotate_cfg_btn.setText(f'{sec}s')
        for s, act in self._rotate_interval_actions.items():
            act.setChecked(s == sec)
        if self.auto_rotate:
            self._start_rotate_timer()
        if save:
            self._save_settings()

    def set_rotate_scope(self, scope: str, save: bool = True) -> None:
        if scope not in ROTATION_SCOPES:
            return
        self.rotate_scope = scope
        if scope == 'selected':
            sid, _ = self._selected_tree_target()
            if sid in self.sources:
                self._rotate_selected_key = source_key(sid)
        for key, action in self._rotate_scope_actions.items():
            action.setChecked(scope == key)
        self._choose_cameras_act.setText(f'Choose cameras ({sum(map(len, self.tour_cameras.values()))})…')
        if self.auto_rotate:
            self._skip_until.clear()
            self._source_skip_until.clear()
            self.set_auto_rotate(True, reset_page=True)
        if save:
            self._save_settings()

    def _set_rotate_pause_maximized(self, checked: bool) -> None:
        self.rotate_pause_maximized = bool(checked)
        self._save_settings()

    def rotate_step(self) -> bool:
        """Advance the grid by one page across the rotation pool; returns True if rotated."""
        if self.rotate_pause_maximized and self.maximized_tile is not None:
            return False
        pool = self._rotation_pool()
        if self.rotate_fill_grid and self._fill_rotation_gaps(pool):
            self._drop_prefetch()
            return True
        start, page = self._next_page(pool)
        if not page:
            self._drop_prefetch()
            return False
        self.rotate_offset = start
        self._show_rotation_page(page)
        self.hint.setText(f'Rotation · {len(page)} tiles · {len(pool)} cameras · {self.rotate_interval_sec}s')
        return True

    def _show_rotation_page(self, page: list[tuple[str, int]]):
        self._rotation_tail = page[-1] if page else None
        self._ensure_tiles(self.grid_size)
        # Detach overlapping streams before assign() resets the old decoders.
        # Key by camera and quality so a slot never inherits another feed.
        carry = {}
        for tile in self.tiles[:self.grid_size]:
            a = tile.assignment
            if a and (a.source_id, a.channel) in page and a.source_id in self.sessions:
                tile.stop_recording()
                carry[(a.source_id, a.channel, a.stream)] = (
                    tile.decoder, tile.pending_image or tile.last_image, tile.last_frame_at)
                tile.decoder = Decoder()
                tile.reset_activity()
        for i, (sid, ch) in enumerate(page):
            self.assign_tile(i, sid, ch, reconcile=False)
            tile = self.tiles[i]
            key = (sid, ch, tile.assignment.stream)
            if key in carry:
                tile.decoder, frame, received = carry.pop(key)
                if received is not None and time.monotonic() - received < ROTATE_FRAME_GRACE:
                    tile._frame_times.append(received)
                    tile.pending_image = frame
                    tile.paint_pending()
            elif key in self._prefetch:
                tile.decoder = self._prefetch.pop(key)
                preview = self._previews.pop(key, None)
                if preview and time.monotonic() - preview[0] < ROTATE_FRAME_GRACE:
                    tile._frame_times.append(preview[0])
                    tile.pending_image = preview[1]
                    tile.paint_pending()
        self._drop_prefetch(reconcile=False)
        for tile in self.tiles[len(page):self.grid_size]:
            self._pending_slots.pop(tile.index, None)
            self._park_camera(tile)
            tile.clear_slot()
        if self.live_active:
            self.reconcile_sessions()

    def clear_tile(self, idx: int) -> None:
        self._standby.clear()
        self._pending_slots.pop(idx, None)
        if 0 <= idx < len(self.tiles):
            self.tiles[idx].clear_slot()
            if self.live_active:
                self.reconcile_sessions()

    def clear_all_tiles(self) -> None:
        self._pending_slots.clear()
        for tile in self.tiles:
            tile.clear_slot()
        self.stop_all()

    def _auto_stream_for(self, tile: VideoTile, sid: str, channel: int, current: int = 1) -> int:
        if self.skip_inactive and self._skip_until.get((sid, channel, 0), 0) > time.monotonic():
            return 1
        if self.maximized_tile is not None:
            return 0 if tile.index == self.maximized_tile else 1
        # Different upgrade and downgrade thresholds avoid flapping while resizing.
        threshold = SUB_AREA if current == 0 else MAIN_AREA
        return 0 if tile.width() * tile.height() >= threshold else 1

    @staticmethod
    def _update_quality_label(tile: VideoTile):
        label = 'MAIN' if tile.assignment.stream == 0 else 'SUB'
        tile.stream_btn.setText(label)
        mode = 'Auto quality' if tile.auto_stream else 'Manual quality'
        tile.stream_btn.setToolTip(f'{mode} · {label}. Click to switch manually.')

    def _set_tile_quality(self, tile: VideoTile, stream: int) -> bool:
        changed = tile.assignment.stream != stream
        if changed:
            tile.assignment.stream = stream
            policy = self.source_transport.get(tile.assignment.source_id)
            if policy in ('SDK', 'DIRECT ONLY'):
                tile.set_transport(policy)
            tile.decoder.reset()
            tile.pending_image = None
            tile.reset_activity()
        self._update_quality_label(tile)
        return changed

    def _refresh_auto_quality(self):
        changed = False
        for tile in self.tiles[:self.grid_size]:
            a = tile.assignment
            if a and tile.auto_stream:
                stream = self._auto_stream_for(tile, a.source_id, a.channel, a.stream)
                if stream != a.stream:
                    changed |= self._set_tile_quality(tile, stream)
        if changed and self.live_active:
            self.reconcile_sessions()

    def _toggle_tile_auto(self, idx: int):
        tile = self.tiles[idx]
        if tile.assignment and tile._has_stream_choice:
            tile.auto_stream = not tile.auto_stream
            self._update_quality_label(tile)
            self._refresh_auto_quality()

    def _toggle_tile_stream(self, idx: int) -> None:
        tile = self.tiles[idx]
        if not tile.assignment or not tile._has_stream_choice:
            return
        tile.auto_stream = False
        self._set_tile_quality(tile, 1 - tile.assignment.stream)
        if self.live_active:
            self.reconcile_sessions()

    def _on_default_stream_changed(self) -> None:
        self.default_stream = int(self.stream_box.currentData())
        if self.auto_rotate:
            self._start_rotate_timer()
        for tile in self.tiles:
            a = tile.assignment
            if a and tile._has_stream_choice:
                tile.auto_stream = self.default_stream == AUTO_STREAM
                stream = self._auto_stream_for(tile, a.source_id, a.channel) if tile.auto_stream else self.default_stream
                self._set_tile_quality(tile, stream)
        self._save_settings()
        if self.live_active:
            self.reconcile_sessions()

    def _on_policy_toggled(self) -> None:
        self._standby.clear()
        self._save_settings()
        self._update_badge()
        # Drop relay-capable sessions immediately when the policy changes.
        if self.live_active:
            if self.auto_rotate:
                self._drop_prefetch(reconcile=False)
                self._schedule_prefetch()
            for sid in list(self.sessions):
                src = self.sources.get(sid)
                if src and (self._a_blocked(src) or (
                        src.kind == 'easylive' and self.source_transport.get(sid) != 'DIRECT')):
                    self._stop_source(sid)
            self.reconcile_sessions()
        if self.a_client and not self.a_client.direct_only and not self.relay_check.isChecked() and self._a_handle:
            self._restart_p2pa()
        if self.a_client and self.a_client.direct_only and self.relay_check.isChecked():
            self.hint.setText('P2P(A) stays direct only until you sign out and sign in again.')

    # ---- Multi-source session orchestration ----

    def _standby_changed(self, enabled):
        if self._loading_settings:
            return
        if not enabled:
            self._standby.clear()
            self.reconcile_sessions()
        self._save_settings()

    def _park_camera(self, tile):
        a = tile.assignment
        if not a or not self.standby_action.isChecked() or a.source_id not in self.sessions:
            return
        src = self.sources.get(a.source_id)
        if not src or (src.kind == 'easylive' and self.relay_check.isChecked()):
            return
        if src.a_client and not src.a_client.direct_only:
            return
        at = tile.last_frame_at
        now = time.monotonic()
        image = tile.pending_image or tile.last_image
        if at is None or now - at >= ROTATE_FRAME_GRACE or image is None:
            return
        tile.stop_recording()
        if src.a_client:
            src.a_client.switching(src.a_recorder.pacing.interval == 0.15)
        key = (a.source_id, a.channel)
        self._standby.pop(key, None)
        self._standby[key] = Standby(a.stream, tile.decoder, now + STANDBY_SECONDS, (at, image))
        tile.decoder = Decoder()

    def _forget_background(self, sid):
        for pool in (self._standby, self._prefetch, self._previews):
            for key in list(pool):
                if key[0] == sid:
                    del pool[key]

    def _trim_standby(self):
        now = time.monotonic()
        visible = {(a.source_id, a.channel) for t in self.tiles[:self.grid_size] if (a := t.assignment)}
        for key, saved in list(self._standby.items()):
            if (key in visible or key[0] not in self.sessions or now >= saved.expires
                    or now - saved.preview[0] >= ROTATE_FRAME_GRACE):
                del self._standby[key]
        while len(self._standby) > STANDBY_LIMIT:
            del self._standby[next(iter(self._standby))]

    def _maintain_playback(self):
        if self.closing:
            return
        if self._collect_pacing():
            self._save_settings()
        before = len(self._standby)
        self._trim_standby()
        if before != len(self._standby):
            self.reconcile_sessions()
        if not self.live_active or not self.reconnect_check.isChecked():
            return
        now = time.monotonic()
        groups = {}
        for tile in self.tiles[:self.grid_size]:
            a = tile.assignment
            if a and a.source_id in self.sessions:
                groups.setdefault((a.source_id, a.channel), []).append(tile)
        for (sid, ch), tiles in groups.items():
            session = self.sessions.get(sid)
            if not session or session.retrying or session.stream_ready_at is None:
                continue
            # Duplicate tiles share a subscription. Any recent decode proves it is live.
            if any(now - (t.last_frame_at if t.last_frame_at is not None else
                          max(t.stream_started_at, session.stream_ready_at))
                   < (FREEZE_SECONDS if t.last_frame_at is not None else 30) for t in tiles):
                continue
            for tile in tiles:
                tile.decoder.reset()
                tile.reset_activity()
                tile.last_image = tile.pending_image = None
                tile.canvas.setPixmap(QPixmap())
                tile.meta_lbl.clear()
                tile.set_status_text('Reconnecting camera…')
            if self.sources[sid].kind == 'rtsp':
                self._stop_source(sid)
                self.reconcile_sessions()
            else:
                session.restart_channel((ch, min(t.assignment.stream for t in tiles)))

    def _desired_channels_by_source(self) -> dict[str, list[tuple[int, int]]]:
        """Collect all unique (channel, stream) pairs per source across active grid tiles."""
        per_source_map: dict[str, dict[int, int]] = {}
        order = list(range(self.grid_size))
        if self.maximized_tile in order:
            order.insert(0, order.pop(self.maximized_tile))
        for i in order:
            a = self.tiles[i].assignment
            if a is None or a.source_id not in self.sources:
                continue
            ch_map = per_source_map.setdefault(a.source_id, {})
            # If two tiles show the same channel with different stream types, prefer Main (0)
            if a.channel not in ch_map or a.stream == 0:
                ch_map[a.channel] = a.stream
        for sid, channel, stream in self._prefetch:
            if sid in self.sources:
                per_source_map.setdefault(sid, {}).setdefault(channel, stream)
        for (sid, channel), saved in self._standby.items():
            if sid in self.sessions:
                per_source_map.setdefault(sid, {}).setdefault(channel, saved.stream)
        return {sid: list(ch_map.items()) for sid, ch_map in per_source_map.items() if ch_map}

    def toggle_live(self) -> None:
        if self.live_active or self.sessions:
            self.stop_all()
        else:
            self.connect_all()

    def connect_all(self) -> None:
        desired = self._desired_channels_by_source()
        if not desired:
            sid, ch = self._selected_tree_target()
            if sid and sid in self.sources:
                self.assign_tile(self.selected_tile, sid, ch or 1, self.default_stream, reconcile=False)
                desired = self._desired_channels_by_source()
        if not desired:
            self.hint.setText('Assign at least one channel to the grid before connecting.')
            return
        self.live_active = True
        self.go.setText('Stop all')
        self.reconcile_sessions()

    def stop_all(self) -> None:
        self._standby.clear()
        self._drop_prefetch(reconcile=False)
        self._a_resume = False
        for slot in self._pending_slots.values():
            slot['live'] = False
        if self.auto_rotate:
            self.set_auto_rotate(False)
        self.live_active = False
        self.go.setText('Connect')
        for tile in self.tiles:
            tile.stop_recording()
        for sid in list(self.sessions):
            self._stop_source(sid)
        self._update_badge()

    def _stop_source(self, source_id: str) -> None:
        for tile in self.tiles:
            if tile.assignment and tile.assignment.source_id == source_id:
                tile.stop_recording()
        self._forget_background(source_id)
        sess = self.sessions.pop(source_id, None)
        if sess is not None:
            src = self.sources.get(source_id)
            if src and src.kind == 'p2pa' and src.a_client:
                src.a_client.switching(sess.stream_ready_at is not None and src.a_recorder.pacing.interval == 0.15)
            sess.stop.set()
        self.source_transport.pop(source_id, None)
        self._update_badge()

    def reconcile_sessions(self) -> None:
        if not self.live_active:
            return
        self._trim_standby()
        desired = self._desired_channels_by_source()

        # Stop sources no longer displayed in the grid
        for sid in list(self.sessions):
            if sid not in desired:
                self._stop_source(sid)

        # Start or dynamically update needed sources
        if self._recover_closed_a(desired):
            desired = self._desired_channels_by_source()
        for sid, channels in desired.items():
            a_client = self.sources[sid].a_client
            if a_client and a_client.closed.is_set():
                self._on_source_status(sid, 'P2P(A) helper stopped. Use the P2P(A) button to reconnect.')
                continue
            if self._a_blocked(self.sources[sid]):
                self._on_source_status(sid, 'Sign out of P2P(A) and sign in again with relay off for direct-only playback.')
                continue
            if sid in self.sessions:
                self.sessions[sid].set_channels(channels)
            else:
                self._start_source_session(sid, channels)

        if not desired and not self._a_resume and not (self.auto_rotate and self.skip_inactive):
            self.live_active = False
            self.go.setText('Connect')
        self._update_badge()

    def _start_source_session(self, source_id: str, channels: list[tuple[int, int]]) -> None:
        src = self.sources.get(source_id)
        if src is None:
            return

        def on_frame(ch: int, kind: int, data: bytes) -> None:
            if self.sessions.get(source_id) is not sess:
                return
            visible = False
            for tile in self.tiles[:self.grid_size]:
                a = tile.assignment
                if a and a.source_id == source_id and a.channel == ch:
                    visible = True
                    tile.push_packet(kind, data)
            if visible:
                return
            saved = self._standby.get((source_id, ch))
            if saved:
                for img in saved.decoder.decode(kind, data):
                    saved.preview = (time.monotonic(), img)
                return
            for stream in (0, 1):
                key = (source_id, ch, stream)
                decoder = self._prefetch.get(key)
                if decoder:
                    for img in decoder.decode(kind, data):
                        if self._prefetch.get(key) is decoder:
                            self._previews[key] = (time.monotonic(), img)
                    return

        sess = Session(
            status=lambda msg, s=source_id: self.signals.status.emit(s, msg),
            frame=on_frame,
            on_meta=lambda n, s=source_id: self.signals.meta.emit(s, n),
            on_transport=lambda tr, s=source_id: self.signals.transport.emit(s, tr),
        )
        self.sessions[source_id] = sess
        allow_relay = self.relay_check.isChecked()
        auto_reconnect = self.reconnect_check.isChecked()

        for i in range(self.grid_size):
            a = self.tiles[i].assignment
            if a and a.source_id == source_id:
                self.tiles[i].reset_activity()
                self.tiles[i].set_status_text(f'Connecting to {src.name}…')

        def worker():
            try:
                msg = sess.run_source(
                    src,
                    channels=channels,
                    preview=True,
                    allow_relay=allow_relay,
                    auto_reconnect=auto_reconnect,
                    client=self.easylive_client if src.kind == 'easylive' else None,
                )
            except Stopped:
                msg = 'Stopped'
            except Problem as e:
                msg = str(e)
            except (sp.SubprocessError, FileNotFoundError):
                msg = 'Check Colima, SSH access and helper binaries.'
            except (OSError, ValueError):
                msg = 'Connection unavailable. Check the network and recorder address.'
            except Exception as e:
                msg = f'Stopped: {e}'
            self.signals.done.emit(source_id, sess, msg or 'Stopped')

        threading.Thread(target=worker, daemon=True).start()

    def _test_selected_source(self) -> None:
        sid, _ = self._selected_tree_target()
        if not sid:
            a = self.tiles[self.selected_tile].assignment
            sid = a.source_id if a else next(iter(self.sources), None)
        if sid:
            self.test_source(sid)

    def test_source(self, source_id: str) -> None:
        src = self.sources.get(source_id)
        if src is None:
            return
        self.hint.setText(f'Testing login for {src.name}…')
        allow_relay = self.relay_check.isChecked()

        def worker():
            sess = Session(
                status=lambda msg, s=source_id: self.signals.status.emit(s, msg),
                frame=None,
                on_meta=lambda n, s=source_id: self.signals.meta.emit(s, n),
            )
            try:
                res = sess.run_source(
                    src,
                    channels=[(1, 1)],
                    preview=False,
                    allow_relay=allow_relay,
                    auto_reconnect=False,
                    client=self.easylive_client if src.kind == 'easylive' else None,
                )
            except Exception as exc:
                res = str(exc)
            self.signals.test_done.emit(source_id, res or 'Done')

        threading.Thread(target=worker, daemon=True).start()

    # ---- Signal handlers ----

    def _on_source_status(self, source_id: str, msg: str) -> None:
        self.source_status[source_id] = msg
        src = self.sources.get(source_id)
        prefix = f'{src.name}: ' if src else ''
        self.hint.setText(prefix + msg)
        for i in range(self.grid_size):
            a = self.tiles[i].assignment
            if a and a.source_id == source_id:
                self.tiles[i].set_status_text(msg)

    def _refresh_a_routes(self):
        # Separate the source policy from the main player's sampled route.
        if not self.a_client:
            return
        for tile in self.tiles[:self.grid_size]:
            a = tile.assignment
            if not a:
                continue
            policy = self.source_transport.get(a.source_id)
            if policy not in ('SDK', 'DIRECT ONLY'):
                continue
            session = self.sessions.get(a.source_id)
            label = policy
            if session and a.stream == 0 and tile.last_frame_at is not None and time.monotonic() - tile.last_frame_at < 5:
                route = session.p2pa_route(self.a_client, a.channel)
                if route != 'SDK':
                    label = route
            if label != tile._transport:
                tile.set_transport(label)

    def _on_source_transport(self, source_id: str, transport: str) -> None:
        if source_id not in self.sessions:
            return
        self.source_transport[source_id] = transport
        for tile in self.tiles:
            if tile.assignment and tile.assignment.source_id == source_id:
                tile.set_transport(transport)
        self._update_badge()
        self._rebuild_tree()

    def _on_source_meta(self, source_id: str, channel_count: int) -> None:
        src = self.sources.get(source_id)
        if src is None or channel_count <= 0:
            return
        if len(src.channels) != channel_count:
            existing = dict(src.channels)
            src.channels = [(i, existing.get(i, f'Channel {i:02d}')) for i in range(1, channel_count + 1)]
            self._rebuild_tree()

    def _on_source_done(self, source_id: str, session: Session, msg: str) -> None:
        # A prior page's delayed shutdown must not remove a newer connection.
        if source_id in self.sessions and self.sessions[source_id] is not session:
            return
        if self.sessions.get(source_id) is session and self._recover_closed_a([source_id]):
            return
        self._forget_background(source_id)
        self.sessions.pop(source_id, None)
        self.source_transport.pop(source_id, None)
        src = self.sources.get(source_id)
        if src and self.live_active and self._a_blocked(src):
            msg = 'Sign out of P2P(A) and sign in again with relay off for direct-only playback.'
        self.source_status[source_id] = msg
        for tile in self.tiles:
            if tile.assignment and tile.assignment.source_id == source_id:
                tile.stop_recording()
                tile.last_image = None
                tile.pending_image = None
                tile.canvas.setPixmap(QPixmap())
                tile.set_transport('')
                tile.set_status_text(msg)
        waiting_for_permission = self.live_active and any(
            self._a_blocked(self.sources[sid]) for sid in self._desired_channels_by_source()
        )
        if not self.sessions and not waiting_for_permission and not (self.auto_rotate and self.skip_inactive):
            self.live_active = False
            self.go.setText('Connect')
        self._update_badge()
        self._rebuild_tree()
        if self.closing and not self.sessions:
            self.close()

    def _on_test_done(self, source_id: str, result: str) -> None:
        src = self.sources.get(source_id)
        name = src.name if src else source_id
        self.hint.setText(f'Test [{name}]: {result}')

    def _update_badge(self) -> None:
        active = len(self.sessions)
        transports = set(self.source_transport.values())
        if 'DIRECT ONLY' in transports:
            transports.add('DIRECT')
        if active == 0:
            self.badge.setObjectName('state')
            self.badge.setText('DIRECT FIRST · RELAY ON' if self.relay_check.isChecked() else 'DIRECT ONLY')
        elif 'SDK' in transports:
            self.badge.setObjectName('stateRelay')
            self.badge.setText(f'{active} LIVE · RELAY POSSIBLE')
        elif 'RELAY' in transports and 'DIRECT' in transports:
            self.badge.setObjectName('stateRelay')
            self.badge.setText(f'{active} SOURCES · MIXED DIRECT/RELAY')
        elif 'RELAY' in transports:
            self.badge.setObjectName('stateRelay')
            self.badge.setText(f'{active} LIVE · RELAY')
        elif 'DIRECT ONLY' in transports:
            self.badge.setObjectName('state')
            self.badge.setText(f'{active} SOURCES · DIRECT ONLY' if not self.relay_check.isChecked()
                               else f'{active} SOURCES · DIRECT')
        elif 'DIRECT' in transports:
            self.badge.setObjectName('state')
            self.badge.setText(f'{active} LIVE · DIRECT')
        else:
            self.badge.setObjectName('state')
            self.badge.setText(f'CONNECTING ({active})')
        self.badge.style().polish(self.badge)

    # ---- Painting, Snapshots, Recording, Fullscreen ----

    def paintVideo(self) -> None:
        for i, tile in enumerate(self.tiles):
            if tile.isVisible():
                tile.paint_pending()

    def _snapshot_tile(self, idx: int) -> None:
        if not (0 <= idx < len(self.tiles)):
            return
        path = self.tiles[idx].save_snapshot()
        if path:
            self.hint.setText(f'Snapshot saved: {path}')
        else:
            self.hint.setText('No decoded video frame on the selected tile yet.')

    def _toggle_record_tile(self, idx: int) -> None:
        if not (0 <= idx < len(self.tiles)):
            return
        started, path = self.tiles[idx].toggle_recording()
        if started and path:
            self.hint.setText(f'Recording MP4: {path}')
        elif path:
            self.hint.setText(f'Finishing recording: {path}')
        else:
            self.hint.setText('Assign a channel to the selected tile before recording.')

    def _recording_result(self, path: Path, error: str) -> None:
        if error:
            message = f'Recording failed for {path.name}: {error}'
            self.recording_error.setText(f'{escape(message)} &nbsp; <a href="dismiss">Dismiss</a>')
            self.recording_error.show()
            if self.hint.text().endswith(str(path)):
                self.hint.clear()
            if self.closing:
                QMessageBox.warning(self, 'Recording failed', message)
        elif not self.closing:
            self.hint.setText(f'Recording saved: {path}')
        if self.closing and not self.sessions and not any(t._recordings for t in self.tiles):
            QTimer.singleShot(0, self.close)

    def _toggle_sidebar(self, visible: bool) -> None:
        self.sidebar.setVisible(visible)

    def toggle_fullscreen(self) -> None:
        if self.isFullScreen():
            self.showNormal()
        else:
            self.showFullScreen()

    def changeEvent(self, event):
        super().changeEvent(event)
        if event.type() == QEvent.WindowStateChange:
            full = self.isFullScreen()
            self.toolbar.setVisible(not full)
            self.sidebar.setVisible(not full and self.sidebar_btn.isChecked())
            self.hint.setVisible(not full)
            margins = (0, 0, 0, 0) if full else (12, 10, 12, 10)
            self.layout().setContentsMargins(*margins)

    def _on_escape(self) -> None:
        if self.isFullScreen():
            self.toggle_fullscreen()
        elif self.maximized_tile is not None:
            self.toggle_maximize(self.maximized_tile)

    def closeEvent(self, event):
        if not self.closing:
            self._save_settings()
        self.closing = True
        if self._a_pending:
            self._a_pending.cancel_login()
            event.ignore()
            self.hint.setText('Closing Easy7 sign-in…')
            return
        self.quality_timer.stop()
        self.rotate_timer.stop()
        self.prefetch_timer.stop()
        for tile in self.tiles:
            tile.stop_recording()
        if self.sessions:
            self.stop_all()
            event.ignore()
            self.hint.setText('Closing connections…')
            return
        if any(tile._recordings for tile in self.tiles):
            event.ignore()
            self.hint.setText('Finishing recordings…')
            return
        if self.a_client:
            self.a_client.close()
            self.a_client = None
        for acct in list(self.accounts):
            if any(saved is acct for saved in self.saved_sessions.values()):
                acct.clear()  # Leave the Keychain session valid for the next launch.
            elif acct.authenticated:
                threading.Thread(target=self._safe_logout, args=(acct,), daemon=True).start()
        self.accounts.clear()
        event.accept()

    def _safe_logout(self, acct: CloudAccount) -> None:
        try:
            self.easylive_client.logout(acct)
        except Exception:
            acct.clear()


if __name__ == '__main__':
    app = QApplication(sys.argv)
    app.setApplicationName('Channel One')
    window = Window()
    window.show()
    sys.exit(app.exec())
