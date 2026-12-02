# Spectra theming: qutebrowser follows spectra-theming's qutebrowser.py
# live; when it is gone, your own values come back. Sourced at the end of your
# config.py. A file system watcher on its folder wakes the main thread only on
# a change; no IPC, so no window is raised or started. Values are set in memory
# only (never autoconfig.yml); yours are kept the first time a key is set.
import ast
import os
import sys
import types

from qutebrowser.config import config as _qconfig
from qutebrowser.qt.core import QFileSystemWatcher, QObject, Qt, pyqtSignal
from qutebrowser.utils import usertypes

_STATE = "spectra_theming_qutebrowser"


def _file():
    base = os.environ.get("XDG_STATE_HOME") or os.path.expanduser("~/.local/state")
    return os.path.join(base, "spectra", "theming", "qutebrowser.py")


def _stamp(path):
    try:
        s = os.stat(path)
    except OSError:
        return None
    return (s.st_ino, s.st_mtime_ns, s.st_size)


def _read(path):
    """The file's `config.set(key, value)` lines as a dict; never runs it."""
    try:
        with open(path, encoding="utf-8") as f:
            tree = ast.parse(f.read(), path)
    except (OSError, SyntaxError, ValueError):
        return None
    out = {}
    for node in ast.walk(tree):
        if (
            isinstance(node, ast.Call)
            and isinstance(node.func, ast.Attribute)
            and node.func.attr == "set"
            and len(node.args) == 2
        ):
            try:
                out[ast.literal_eval(node.args[0])] = ast.literal_eval(node.args[1])
            except ValueError:
                pass
    return out


class _State(QObject):
    # config.py is read before the app exists: a queued call starts the
    # watcher once the event loop runs.
    ready = pyqtSignal()

    def __init__(self):
        super().__init__()
        self.saved = {}  # key -> your value (usertypes.UNSET: none of yours)
        self.applied = {}  # key -> what was set last
        self.stamp = False
        self.watcher = None
        self.ready.connect(self.watch, Qt.ConnectionType.QueuedConnection)
        self.ready.emit()

    def watch(self):
        self.watcher = QFileSystemWatcher(self)
        self.watcher.fileChanged.connect(self.changed)
        self.watcher.directoryChanged.connect(self.changed)
        self.rewatch()
        self.sync()

    def rewatch(self):
        """The file, its folder (a create, an atomic replace, a delete), or
        while that is missing the nearest folder above it that exists."""
        path = _file()
        want = [path] if os.path.exists(path) else []
        d = os.path.dirname(path)
        while d and not os.path.isdir(d) and os.path.dirname(d) != d:
            d = os.path.dirname(d)
        want.append(d)
        have = self.watcher.files() + self.watcher.directories()
        gone = [p for p in have if p not in want]
        if gone:
            self.watcher.removePaths(gone)
        new = [p for p in want if p not in have]
        if new:
            self.watcher.addPaths(new)

    def changed(self, *_):
        # A rename drops the file's watch: watched again here.
        self.rewatch()
        self.sync()

    def _yours(self, key):
        return _qconfig.instance.get_obj_for_pattern(key, pattern=None)

    def _put(self, key, value):
        if value is usertypes.UNSET:
            _qconfig.instance.unset(key)
        else:
            _qconfig.instance.set_obj(key, value)

    def sync(self, force=False):
        path = _file()
        stamp = _stamp(path)
        if stamp == self.stamp and not force:
            return
        self.stamp = stamp
        want = (_read(path) or {}) if stamp else {}
        if stamp and not want and self.applied:
            return  # half-written or broken: keep what is shown
        inst = _qconfig.instance
        # A value changed since we set it is yours now (config.py re-read, :set).
        for key, value in list(self.applied.items()):
            current = self._yours(key)
            if current != value:
                self.saved[key] = current
        for key in [k for k in self.saved if k not in want]:
            self._put(key, self.saved.pop(key))
            self.applied.pop(key, None)
        for key, value in want.items():
            if key not in self.saved:
                self.saved[key] = self._yours(key)
            try:
                inst.set_obj(key, value)
                self.applied[key] = value
            except Exception as e:  # an unknown key or a bad value: skip it
                print(f"spectra theming: {key}: {e}", file=sys.stderr)


# One state per process; this file runs again with every read of config.py.
_home = sys.modules.setdefault(_STATE, types.ModuleType(_STATE))
_state = getattr(_home, "state", None)
if _state is None:
    _state = _home.state = _State()
    _state.sync(force=True)
else:
    # config.py was read again (:config-source): it set your values anew.
    _state.sync(force=True)
