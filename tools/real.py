#!/usr/bin/env python3
"""Does with GAGA on a real Windows what people do, and brings home what happened: numbers, pictures, a page to read.

    python tools/real.py [OUT] [--zip FILE] [--older FILE] [--seconds 500] [--only NAME,NAME]     ->  OUT/report.md, report.json, *.png

.github/workflows/windows.yml runs it on a computer at GitHub that is thrown away afterwards. Under Wine it can be
rehearsed (tools/wine.sh do wine python.exe tools/real.py); the steps that need the real thing say so. Nowhere else: it
takes over mouse and keyboard, sets the clock to another country (`--only midnight`, `board` or `evening`: to New Year's Eve),
starts the taskbar anew and ends the browser.

It needs nothing but Python. Every step stands alone: one that fails says why, and the next one goes on. The mouse and
the keys are real input, as if they came from a hand.
"""
import argparse
import ctypes as C
import json
import os
import queue
import random
import re
import shutil
import statistics
import struct
import subprocess
import sys
import threading
import time
import traceback
import winreg
import zipfile
import zlib
from collections import namedtuple
from ctypes import wintypes as W
from pathlib import Path
from types import SimpleNamespace

HERE = Path(__file__).resolve().parent.parent

# ---------------------------------------------------------------------------------------------------- what Windows offers
# Handles are as long as pointers, and ctypes would cut them short if nobody told it. H: a handle or a pointer, N: a
# number as long as one, I: int, U: unsigned, T: text. The first letter is what comes back.
API = """
user32 SetProcessDpiAwarenessContext I H
user32 GetSystemMetrics I I
user32 GetForegroundWindow H
user32 SetForegroundWindow I H
user32 GetWindowRect I H H
user32 GetClientRect I H H
user32 GetWindowLongW I H I
user32 GetClassNameW I H H I
user32 GetWindowTextW I H H I
user32 GetWindowThreadProcessId U H H
user32 GetGUIThreadInfo I U H
user32 EnumWindows I H N
user32 EnumChildWindows I H H N
user32 FindWindowW H T T
user32 IsWindowVisible I H
user32 SetWindowPos I H H I I I I U
user32 ShowWindow I H I
user32 SendMessageTimeoutW N H U H H U U H
user32 IsHungAppWindow I H
user32 PostMessageW I H U N N
user32 PostThreadMessageW I U U N N
user32 GetMessageW I H H U U
user32 PeekMessageW I H H U U U
user32 TranslateMessage I H
user32 DispatchMessageW N H
user32 DefWindowProcW N H U N N
user32 RegisterClassW U H
user32 CreateWindowExW H U T T U I I I I H H H H
user32 DestroyWindow I H
user32 InvalidateRect I H H I
user32 UpdateWindow I H
user32 FillRect I H H H
user32 GetDC H H
user32 ReleaseDC I H H
user32 SendInput U U H I
user32 GetCursorPos I H
user32 GetCursorInfo I H
user32 LoadCursorW H H H
user32 CopyIcon H H
user32 ClipCursor I H
user32 GetClipCursor I H
user32 MapVirtualKeyW U U U
user32 GetMenuItemCount I H
user32 GetMenuStringW I H U H I U
user32 GetMenuState U H U U
user32 GetMenuItemRect I H H U H
user32 SetWinEventHook H U U H H U U U
user32 UnhookWinEvent I H
user32 EnumDisplaySettingsW I T U H
user32 ChangeDisplaySettingsExW I T H H U H
user32 MonitorFromWindow H H U
user32 GetMonitorInfoW I H H
user32 EnumDisplayMonitors I H H H N
user32 GetGuiResources U H U
user32 OpenClipboard I H
user32 CloseClipboard I
user32 GetClipboardData H U
user32 RegisterClipboardFormatW U T
user32 SetLayeredWindowAttributes I H U U U
user32 SystemParametersInfoW I U U H U
user32 GetDisplayConfigBufferSizes I U H H
user32 QueryDisplayConfig I U H H H H H
user32 DisplayConfigGetDeviceInfo I H
user32 DisplayConfigSetDeviceInfo I H
gdi32 CreateCompatibleDC H H
gdi32 DeleteDC I H
gdi32 SelectObject H H H
gdi32 DeleteObject I H
gdi32 CreateDIBSection H H H U H H U
gdi32 BitBlt I H I I I I H I I U
gdi32 StretchBlt I H I I I I H I I I I U
gdi32 SetStretchBltMode I H I
gdi32 SetBrushOrgEx I H I I H
gdi32 GdiFlush I
gdi32 CreateSolidBrush H U
gdi32 CreateFontW H I I I I I U U U U U U U U T
gdi32 SetTextColor U H U
gdi32 SetBkColor U H U
gdi32 TextOutW I H I I T I
kernel32 OpenProcess H U I U
kernel32 CloseHandle I H
kernel32 TerminateProcess I H U
kernel32 WaitForSingleObject U H U
kernel32 GetExitCodeProcess I H H
kernel32 GetProcessTimes I H H H H H
kernel32 GetSystemTimes I H H H
kernel32 QueryProcessCycleTime I H H
kernel32 QueryThreadCycleTime I H H
kernel32 GetCurrentThread H
kernel32 GetProcessHandleCount I H H
kernel32 K32GetProcessMemoryInfo I H H U
kernel32 GetCurrentThreadId U
kernel32 OpenThread H U I U
kernel32 SuspendThread U H
kernel32 ResumeThread U H
kernel32 CreateToolhelp32Snapshot H U U
kernel32 Process32FirstW I H H
kernel32 Process32NextW I H H
kernel32 SetThreadExecutionState U U
kernel32 GetSystemTimePreciseAsFileTime I H
kernel32 GetLocalTime I H
kernel32 SetLocalTime I H
kernel32 SetSystemTime I H
kernel32 FileTimeToSystemTime I H H
kernel32 GlobalLock H H
kernel32 GlobalUnlock I H
kernel32 GlobalSize N H
kernel32 GetModuleHandleW H T
ntdll NtSuspendProcess I H
ntdll NtResumeProcess I H
ntdll wine_get_version H
shell32 SHQueryUserNotificationState I H
shell32 Shell_NotifyIconGetRect I H H
shell32 SHAppBarMessage N U H
shell32 ExtractIconExW U T I H H U
user32 DrawIconEx I H I I H I I U H U
advapi32 OpenProcessToken I H U H
advapi32 GetTokenInformation I H U H U H
shcore GetDpiForMonitor I H I H H
version GetFileVersionInfoSizeW U T H
version GetFileVersionInfoW I T U U H
version VerQueryValueW I H T H H
winmm waveOutGetNumDevs U
dwmapi DwmFlush I
dwmapi DwmGetWindowAttribute I H U H U
ole32 CoInitializeEx I H U
ole32 CoCreateInstance I H H U H H
oleaut32 SysFreeString I H
"""
KINDS = {"H": C.c_void_p, "N": C.c_ssize_t, "I": C.c_int, "U": C.c_uint, "T": C.c_wchar_p}


def offered():
    out = SimpleNamespace()
    for line in API.split("\n"):
        if line:
            dll, name, back, *args = line.split()
            try:
                f = getattr(C.WinDLL(dll, use_last_error=True), name)
                f.restype, f.argtypes = KINDS[back], [KINDS[a] for a in args]
            except (OSError, AttributeError):
                f = None  # older ones know less
            setattr(out, name, f)
    return out


w = offered()
WINE = w.wine_get_version is not None
# This one wants the place itself, not where it is written down.
w.WindowFromPoint = C.WinDLL("user32").WindowFromPoint
w.WindowFromPoint.restype, w.WindowFromPoint.argtypes = C.c_void_p, [W.POINT]


class Input(C.Structure):
    class Which(C.Union):
        class Mouse(C.Structure):
            _fields_ = [("x", W.LONG), ("y", W.LONG), ("data", W.DWORD), ("flags", W.DWORD), ("time", W.DWORD), ("extra", C.c_size_t)]

        class Key(C.Structure):
            _fields_ = [("vk", W.WORD), ("scan", W.WORD), ("flags", W.DWORD), ("time", W.DWORD), ("extra", C.c_size_t)]

        _fields_ = [("mouse", Mouse), ("key", Key)]

    _anonymous_ = ["of"]
    _fields_ = [("type", W.DWORD), ("of", Which)]


HEAR = C.WINFUNCTYPE(C.c_ssize_t, C.c_void_p, C.c_uint, C.c_ssize_t, C.c_ssize_t)
EACH = C.WINFUNCTYPE(C.c_int, C.c_void_p, C.c_ssize_t)
LIT = C.WINFUNCTYPE(C.c_int, C.c_void_p, C.c_void_p, C.c_void_p, C.c_ssize_t)
EVENT = C.WINFUNCTYPE(None, C.c_void_p, W.DWORD, C.c_void_p, W.LONG, W.LONG, W.DWORD, W.DWORD)


class Class(C.Structure):
    _fields_ = [("style", W.UINT), ("proc", HEAR), ("a", C.c_int), ("b", C.c_int), ("module", C.c_void_p), ("icon", C.c_void_p),
                ("cursor", C.c_void_p), ("brush", C.c_void_p), ("menu", C.c_wchar_p), ("name", C.c_wchar_p)]


class Program(C.Structure):
    _fields_ = [("size", W.DWORD), ("usage", W.DWORD), ("id", W.DWORD), ("heap", C.c_size_t), ("module", W.DWORD), ("threads", W.DWORD),
                ("parent", W.DWORD), ("base", W.LONG), ("flags", W.DWORD), ("name", C.c_wchar * 260)]


class Memory(C.Structure):
    _fields_ = [("size", W.DWORD), ("faults", W.DWORD)] + [
        (n, C.c_size_t) for n in ("most_set", "set", "a", "b", "c", "d", "page", "most_page", "own", "own_set", "shared")]


class Gui(C.Structure):
    """Which windows of a program have the keyboard, the mouse and so on."""
    _fields_ = [("size", W.DWORD), ("flags", W.DWORD)] + [(n, C.c_void_p) for n in ("active", "keys", "mouse", "menu", "moving", "caret")] + [("at", W.RECT)]


class Pointer(C.Structure):
    _fields_ = [("size", W.DWORD), ("flags", W.DWORD), ("shape", C.c_void_p), ("at", W.POINT)]


class Mode(C.Structure):
    """How a screen is run: DEVMODEW, of which only the place and the size matter here."""
    _fields_ = [("device", C.c_wchar * 32), ("a", W.WORD * 2), ("size", W.WORD), ("extra", W.WORD), ("fields", W.DWORD), ("x", W.LONG), ("y", W.LONG), ("b", W.DWORD * 2),
                ("c", C.c_short * 5), ("form", C.c_wchar * 32), ("d", W.WORD), ("bits", W.DWORD), ("w", W.DWORD), ("h", W.DWORD),
                ("e", W.DWORD), ("hz", W.DWORD), ("f", W.DWORD * 8)]


# ---------------------------------------------------------------------------------------------------- time, places, pictures
BEGAN = time.perf_counter()


def now():
    return time.perf_counter() - BEGAN


def until(f, secs, step=0.005):
    """Waits until something is so, and says what it was; or that it never was."""
    end = now() + secs
    while True:
        v = f()
        if v or now() > end:
            return v
        time.sleep(step)


class Rect(namedtuple("Rect", "l t r b")):
    w = property(lambda s: s.r - s.l)
    h = property(lambda s: s.b - s.t)
    x = property(lambda s: (s.l + s.r) // 2)
    y = property(lambda s: (s.t + s.b) // 2)

    def grow(s, x, y=None):
        y = x if y is None else y
        return Rect(s.l - x, s.t - y, s.r + x, s.b + y)

    def within(s, o):
        return Rect(max(s.l, o.l), max(s.t, o.t), min(s.r, o.r), min(s.b, o.b))

    def join(s, o):
        return Rect(min(s.l, o.l), min(s.t, o.t), max(s.r, o.r), max(s.b, o.b))

    def has(s, x, y):
        return s.l <= x < s.r and s.t <= y < s.b

    def meets(s, o):
        return s.l < o.r and o.l < s.r and s.t < o.b and o.t < s.b

    def __str__(s):
        return f"{s.l},{s.t} 到 {s.r},{s.b}"


def rect_of(h):
    r = W.RECT()
    w.GetWindowRect(h, C.byref(r))
    return Rect(r.left, r.top, r.right, r.bottom)


def screen():
    return Rect(0, 0, w.GetSystemMetrics(0), w.GetSystemMetrics(1))


def desk():
    """All screens together. (Where one is smaller than the other, there is nothing beside it.)"""
    l, t, wide, high = (w.GetSystemMetrics(i) for i in (76, 77, 78, 79))
    return Rect(l, t, l + wide, t + high)


def free():
    """The screen without the taskbar."""
    i = (C.c_int * 10)(40)
    w.GetMonitorInfoW(w.MonitorFromWindow(None, 1), C.byref(i))
    return Rect(*i[5:9])


class Pic:
    """A picture Windows can draw into: four bytes a pixel, blue first, from the top down."""

    def __init__(self, wide, high, px=None):
        self.w, self.h = wide, high
        head = struct.pack("<IiiHHIIiiII", 40, wide, -high, 1, 32, 0, 0, 0, 0, 0, 0)
        at = C.c_void_p()
        self.map = w.CreateDIBSection(None, head, 0, C.byref(at), None, 0)
        if not self.map:
            raise OSError(f"no picture of {wide} x {high}")
        self.dc, self.at = w.CreateCompatibleDC(None), at.value
        self.old = w.SelectObject(self.dc, self.map)
        if px:
            C.memmove(self.at, px, wide * high * 4)

    def __del__(self):
        if getattr(self, "map", None):
            w.SelectObject(self.dc, self.old)
            w.DeleteDC(self.dc)
            w.DeleteObject(self.map)

    def grab(self, x, y):
        """What is on the screen there, see-through windows included. (Never the pointer.)"""
        dc = w.GetDC(None)
        w.BitBlt(self.dc, 0, 0, self.w, self.h, dc, x, y, 0x40CC0020)
        w.ReleaseDC(None, dc)
        return self

    def px(self):
        w.GdiFlush()
        return C.string_at(self.at, self.w * self.h * 4)

    def fill(self, rgb, r=None):
        r = r or Rect(0, 0, self.w, self.h)
        b = w.CreateSolidBrush(ref(rgb))
        w.FillRect(self.dc, C.byref(W.RECT(*r)), b)
        w.DeleteObject(b)
        return self

    def plain(self):
        """There is nothing in it but one colour (and a rim, perhaps)."""
        px = self.px()
        some = [px[i : i + 3] for i in range(0, len(px), 4 * 53)]
        return max(some.count(k) for k in set(some)) > 0.97 * len(some)

    def put(self, pic, x, y, scale=1.0, part=None):
        """Another picture, or a part of it, as large as wanted."""
        p = part or Rect(0, 0, pic.w, pic.h)
        # Every pixel of the large one stays a square; the small one is a mean of many.
        w.SetStretchBltMode(self.dc, 3 if scale >= 1 else 4)
        w.SetBrushOrgEx(self.dc, 0, 0, None)
        w.StretchBlt(self.dc, x, y, round(p.w * scale), round(p.h * scale), pic.dc, p.l, p.t, p.w, p.h, 0xCC0020)
        return self

    def text(self, x, y, s, rgb=(255, 255, 255), back=(40, 44, 52), size=15):
        f = w.CreateFontW(-size, 0, 0, 0, 600, 0, 0, 0, 1, 0, 0, 4, 0, "Segoe UI")
        old = w.SelectObject(self.dc, f)
        w.SetTextColor(self.dc, ref(rgb))
        w.SetBkColor(self.dc, ref(back))
        w.TextOutW(self.dc, x, y, s, len(s))
        w.SelectObject(self.dc, old)
        w.DeleteObject(f)
        return self

    def save(self, name, words):
        """Into the folder with the results, and onto the page."""
        book.picture(name, png(self.w, self.h, self.px()), words)


def ref(rgb):
    return rgb[0] | rgb[1] << 8 | rgb[2] << 16


def png(wide, high, px, clear=False):
    n = 4 if clear else 3
    out = bytearray(wide * high * n)
    for i, k in enumerate((2, 1, 0, 3)[:n]):
        out[i::n] = px[k::4]
    row = wide * n
    # Each row as the difference to the one above: that packs twice as well, and all bytes of a row go at once.
    rows, last = [], bytes(row)
    for y in range(high):
        r = bytes(out[y * row : y * row + row])
        rows += b"\2", less(r, last)
        last = r

    def part(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    head = part(b"IHDR", struct.pack(">IIBBBBB", wide, high, 8, 6 if clear else 2, 0, 0, 0))
    return b"\x89PNG\r\n\x1a\n" + head + part(b"IDAT", zlib.compress(b"".join(rows), 5)) + part(b"IEND", b"")


def less(a, b):
    """a - b, byte for byte, each by itself."""
    n = len(a)
    high = int.from_bytes(b"\x80" * n, "little")
    x, y = int.from_bytes(a, "little"), int.from_bytes(b, "little")
    return (((x | high) - (y & ~high)) ^ ((x ^ ~y) & high)).to_bytes(n + 1, "little")[:n]


def cut(px, box, r):
    """The bytes of a part of a picture that was taken at `box`; `r` is a place on the screen, too."""
    r, wide = r.within(box), box.w * 4
    return b"".join(px[(y - box.t) * wide + (r.l - box.l) * 4 : (y - box.t) * wide + (r.r - box.l) * 4] for y in range(r.t, r.b))


def large(p, name, words, scale=2):
    Pic(round(p.w * scale), round(p.h * scale)).put(p, 0, 0, scale).save(name, words)


def shoot(r):
    """A picture of a piece of the screen."""
    r = r.within(desk())
    p = Pic(r.w, r.h).grab(r.l, r.t)
    p.box = r
    return p


def mask(px, low, high):
    """One byte for every pixel: 1 where red, green and blue all lie between those of two colours."""
    m = -1
    for i, lo, hi in zip((2, 1, 0), low, high):
        m &= int.from_bytes(px[i::4].translate(bytes(lo <= v <= hi for v in range(256))), "little")
    return m.to_bytes(len(px) // 4, "little")


# Which differences between two bytes are more than a faint shimmer.
SEEN = bytes(14 < v < 242 for v in range(256))


def changed(a, b):
    """How many pixels differ."""
    d = less(a, b).translate(SEEN)
    return max(d[i::4].count(1) for i in range(3))


class Film:
    """Pictures of a piece of the screen, one after the other, while things are done. All times are seconds of the film."""

    def __init__(self, box, secs, acts=(), every=0.008, enough=None):
        """`enough`: is asked about every picture (its bytes, its place), and ends the film when it says yes."""
        self.box = box.within(desk())
        # When a picture was begun and when it was there; when each thing that was due was really done.
        self.shots, self.done = [], {}
        p, acts, due = Pic(self.box.w, self.box.h), sorted(acts, key=lambda a: a[0]), 0.0
        self.began = began = now()
        while (t := now() - began) < secs or acts:
            while acts and acts[0][0] <= t:
                planned, act = acts.pop(0)
                self.done[planned] = now() - began
                act()
            if t >= due:
                a = now() - began
                p.grab(self.box.l, self.box.t)
                self.shots.append((a, now() - began, p.px()))
                due = max(due + every, t)
                if enough and enough(self.shots[-1][2], self.box):
                    break
            else:
                time.sleep(max(0.0005, min([due - t] + [a[0] - t for a in acts[:1]])))

    def every(self):
        """Milliseconds from one picture to the next."""
        return 1000 * (self.shots[-1][1] - self.shots[0][1]) / max(1, len(self.shots) - 1)

    def fresh(self, since, till):
        """How many of the pictures in this time are different from the one before, for each second."""
        some = [s for s in self.shots if since <= s[1] <= till]
        return sum(a[2] != b[2] for a, b in zip(some, some[1:])) / max(0.01, till - since)

    def sheet(self, name, words, times, zero=0.0, cols=6, scale=1.0):
        """Some of them on one page, each with its time after `zero`."""
        head = 20
        cw, ch = round(self.box.w * scale) + 4, round(self.box.h * scale) + 4 + head
        nearest = {id(s): s for s in (min(self.shots, key=lambda s: abs(s[1] - t)) for t in times)}
        page = Pic(cw * cols, ch * -(-len(nearest) // cols)).fill((40, 44, 52))
        for i, s in enumerate(nearest.values()):
            x, y = i % cols * cw, i // cols * ch
            page.put(Pic(self.box.w, self.box.h, s[2]), x + 2, y + 2 + head, scale)
            page.text(x + 5, y + 2, f"{(s[1] - zero) * 1000:+.0f} ms")
        page.save(name, words)

    def answer(self, press):
        """What follows a press: between which two moments the first new picture came, and which one differs much more
        from the one before it than usual. It breathes all the time, and that alone is no answer."""
        steps = [(a[0] - press, b[1] - press, changed(a[2], b[2])) for a, b in zip(self.shots, self.shots[1:]) if a[2] != b[2]]
        steps = [s for s in steps if -0.8 < s[1] < 0.6 and s[2] > 20]
        usual, after = statistics.median([n for _, t, n in steps if t <= 0] or [0]), [s for s in steps if s[1] > 0]
        first, plain = after[0] if after else (0, None, 0), next((t for _, t, n in after if n > 60 + 1.6 * usual), None)
        return SimpleNamespace(least=max(0.0, first[0]), most=first[1], plain=plain, usual=usual, steps=[(round(t * 1000), n) for _, t, n in after])

    def strip(self, name, words, n=18, cols=6, scale=0.5, zero=0.0, since=0.0):
        """The whole of it from `since` on, in so many pictures at even distances."""
        self.sheet(name, words, [since + (self.shots[-1][1] - since) * i / (n - 1) for i in range(n)], zero, cols, scale)

    def over(self, much=0.06):
        """When it was over: from then on every picture is like the last one, but for a breath."""
        last, t = self.shots[-1][2], self.shots[-1][1]
        for s in reversed(self.shots):
            if changed(s[2], last) > much * self.box.w * self.box.h:
                break
            t = s[1]
        return t

    def outline(self, y, reach=6):
        """For every picture: how far to the right the duck reaches at this height of the screen."""
        wide, out = self.box.w, []
        for s in self.shots:
            ground = mask(cut(s[2], self.box, Rect(self.box.l, y - reach, self.box.r, y + reach)), *GROUND)
            out.append((s[1], self.box.l + max(ground.rfind(b"\0", i, i + wide) - i for i in range(0, len(ground), wide))))
        return out


# ---------------------------------------------------------------------------------------------------- hands
LEFT, RIGHT = (2, 4), (8, 16)
ESC, ENTER, TAB, ALT, WIN, DOWN, F11 = 0x1B, 0x0D, 0x09, 0x12, 0x5B, 0x28, 0x7A


def send(*inputs):
    if w.SendInput(len(inputs), (Input * len(inputs))(*inputs), C.sizeof(Input)) != len(inputs):
        raise OSError(f"系统没有收下这次输入（{C.get_last_error()}）")


def hand(flags, x=None, y=None, data=0):
    i = Input(type=0)
    if x is not None:
        # As shares of all screens together: 65536 is all of it.
        s = desk()
        i.mouse.x, i.mouse.y, flags = -(-(x - s.l) * 65536 // s.w), -(-(y - s.t) * 65536 // s.h), flags | 0xC001
    i.mouse.flags, i.mouse.data = flags, data
    send(i)


def move(x, y):
    global rests
    with holding:
        rests = False
        hand(0, x, y)


# The pointer lies in its corner, and nobody needs it. One hand at a time.
rests, holding = False, threading.Lock()


def aside():
    """The pointer goes where it is in nobody's way."""
    global rests
    f = free()
    move(f.l + 12, f.b - 12)
    rests = WINE


def fidget():
    """Only in Wine: it takes it for an input whenever a window of the duck changes, and the duck thinks that somebody types,
    and waits. An input while the pointer moves is no key; so there it is never quite still in its corner."""
    n = 0
    while True:
        time.sleep(0.008)
        n += 1
        with holding:
            if rests:
                f = free()
                hand(0, f.l + 4 + abs(n % 80 - 40), f.b - 4 - abs(n % 62 - 31))


def down(button=LEFT):
    hand(button[0])


def when(f, secs):
    """While other things are done: the moment something becomes so (none if it does not). To be called for the answer."""
    back = queue.Queue()
    threading.Thread(target=lambda: back.put(until(lambda: f() and now(), secs, 0.002)), daemon=True).start()
    return back.get


def meanwhile(acts):
    """Does things while a film is taken, each at its time and not when a picture is finished."""

    def f(began=now()):
        for t, act in acts:
            time.sleep(max(0, began + t - now()))
            act()

    threading.Thread(target=f, daemon=True).start()


def up(button=LEFT):
    hand(button[1])
    if WINE and duck and button is LEFT:
        # Beside its picture Wine tells the duck nothing of that: there, only the program in front may hold on to the mouse.
        w.PostMessageW(duck.body, 0x202, 0, 0)


def click(x, y, button=LEFT, held=0.07):
    move(x, y)
    time.sleep(0.06)
    down(button)
    time.sleep(held)
    up(button)


def way(t, secs, a, b):
    """How a hand goes from one place to another, as things to do in a film: slowly at the beginning and at the end."""
    n = max(1, round(secs / 0.008))
    for i in range(1, n + 1):
        k = (i / n) ** 2 * (3 - 2 * i / n)
        yield t + secs * i / n, lambda x=round(a[0] + (b[0] - a[0]) * k), y=round(a[1] + (b[1] - a[1]) * k): move(x, y)


def key(*codes):
    """Keys that are pressed together."""

    def one(vk, flags):
        far = 1 if vk in (DOWN, WIN) else 0
        i = Input(type=1)
        i.key.vk, i.key.scan, i.key.flags = vk, w.MapVirtualKeyW(vk, 0), flags | far
        return i

    for vk in codes:
        send(one(vk, 0))
        time.sleep(0.02)
    for vk in reversed(codes):
        send(one(vk, 2))


def write(s):
    for c in s:
        key(ord(c.upper()))
        time.sleep(0.02)


# ---------------------------------------------------------------------------------------------------- windows
def text_of(f, h):
    b = C.create_unicode_buffer(256)
    f(h, b, 256)
    return b.value


def about(h):
    """What anybody can see of a window."""
    pid = W.DWORD()
    w.GetWindowThreadProcessId(h, C.byref(pid))
    cloak = W.DWORD()
    w.DwmGetWindowAttribute(h, 14, C.byref(cloak), 4)
    return SimpleNamespace(h=h, pid=pid.value, kind=text_of(w.GetClassNameW, h), title=text_of(w.GetWindowTextW, h), at=rect_of(h),
                           shows=bool(w.IsWindowVisible(h)) and not cloak.value, style=w.GetWindowLongW(h, -16) & 0xFFFFFFFF, ex=w.GetWindowLongW(h, -20) & 0xFFFFFFFF)


def name_of(h):
    a = about(h) if h else None
    return f"{a.kind}「{a.title[:40]}」" if a else "没有窗口"


def windows(of=None):
    """All of them from top to bottom; `of`: those inside of one."""
    found = []
    f = EACH(lambda h, _: found.append(h) or 1)
    w.EnumChildWindows(of, f, 0) if of else w.EnumWindows(f, 0)
    return [about(h) for h in found]


def ask(h, message, a=0, b=0, ms=1000):
    """Sends a message and waits for the word, but not for ever."""
    back = C.c_size_t()
    ok = w.SendMessageTimeoutW(h, message, a, b, 2, ms, C.byref(back))
    return back.value if ok else None


def programs(name):
    s = w.CreateToolhelp32Snapshot(2, 0)
    p, found = Program(size=C.sizeof(Program)), []
    more = w.Process32FirstW(s, C.byref(p))
    while more:
        if p.name.lower() == name.lower():
            found.append(p.id)
        more = w.Process32NextW(s, C.byref(p))
    w.CloseHandle(s)
    return found


def double_click(file):
    """The program with the desktop starts it, with the rights people have. What we start ourselves gets ours."""
    subprocess.Popen(["explorer.exe", str(file)] if w.FindWindowW("Shell_TrayWnd", None) and not WINE else [str(file)])


def end(pid):
    """At once, without asking it."""
    if p := w.OpenProcess(1, 0, pid):
        w.TerminateProcess(p, 1)
        w.CloseHandle(p)


class Hall(threading.Thread):
    """My own windows, and ears for what happens to those of others. Windows talks only to the thread that has made a
    window, and only as long as that one listens."""

    MOUSE = {0x201: "左键按下", 0x202: "左键松开", 0x204: "右键按下", 0x205: "右键松开", 0x20A: "滚轮", 0x102: "打字", 0x8: "失去键盘", 0x7: "得到键盘"}

    def __init__(self):
        super().__init__(daemon=True)
        self.jobs, self.ready = queue.Queue(), threading.Event()
        # What my windows were told: when, which, what, where. Who came to the front. What the duck's windows did.
        self.heard, self.fronts, self.blinks = [], [], []
        self.names, self.colours, self.hooks = {}, {}, []
        self.start()
        self.ready.wait(10)

    def run(self):
        self.id = w.GetCurrentThreadId()
        self.proc, self.front, self.blink = HEAR(self.hear), EVENT(self.on_front), EVENT(self.on_blink)
        w.RegisterClassW(C.byref(Class(proc=self.proc, name="real.py", module=w.GetModuleHandleW(None), cursor=w.LoadCursorW(None, 32512))))
        # 3: another window comes to the front, whoever does that, and be it for a moment only.
        w.SetWinEventHook(3, 3, None, self.front, 0, 0, 0)
        m = W.MSG()
        w.PeekMessageW(C.byref(m), None, 0, 0, 0)
        self.ready.set()
        while w.GetMessageW(C.byref(m), None, 0, 0) > 0:
            if m.message == 0x8000 and not m.hWnd:
                f, back = self.jobs.get()
                try:
                    back.put((f(), None))
                except Exception as e:
                    back.put((None, e))
            w.TranslateMessage(C.byref(m))
            w.DispatchMessageW(C.byref(m))

    def do(self, f):
        back = queue.Queue()
        self.jobs.put((f, back))
        w.PostThreadMessageW(self.id, 0x8000, 0, 0)
        v, e = back.get(timeout=10)
        if e:
            raise e
        return v

    def hear(self, h, message, a, b):
        if message == 0x14 and h in self.colours:
            r = W.RECT()
            w.GetClientRect(h, C.byref(r))
            brush = w.CreateSolidBrush(ref(self.colours[h]))
            w.FillRect(a, C.byref(r), brush)
            w.DeleteObject(brush)
            return 1
        if message in self.MOUSE:
            p = W.POINT()
            w.GetCursorPos(C.byref(p))
            self.heard.append((now(), self.names.get(h), self.MOUSE[message], p.x, p.y))
        if message == 0x10:
            return 0
        return w.DefWindowProcW(h, message, a, b)

    def on_front(self, _hook, _event, h, *_):
        self.fronts.append((now(), about(h) if h else None))

    def on_blink(self, _hook, event, h, what, *_):
        if what == 0 and h:
            self.blinks.append((now(), {0x8002: "出现", 0x8003: "消失", 0x800B: "移动"}.get(event, hex(event)), h))

    def follow(self, pid):
        """Listens to the windows of this program only."""

        def f():
            while self.hooks:
                w.UnhookWinEvent(self.hooks.pop())
            self.hooks.append(w.SetWinEventHook(0x8002, 0x8003, None, self.blink, pid, 0, 0))

        self.do(f)

    def window(self, name, rgb, r, ex=0, style=0x80000000, behind=None):
        """A window of one colour. It comes up without taking the keyboard."""

        def f():
            h = w.CreateWindowExW(ex, "real.py", name, style, r.l, r.t, r.w, r.h, None, None, w.GetModuleHandleW(None), None)
            self.names[h], self.colours[h] = name, rgb
            w.SetWindowPos(h, behind, 0, 0, 0, 0, 0x53)
            w.UpdateWindow(h)
            return h

        return self.do(f)

    def close(self, h):
        self.do(lambda: w.DestroyWindow(h))

    def paint(self, h, rgb):
        self.colours[h] = rgb
        self.do(lambda: w.InvalidateRect(h, None, 1) and w.UpdateWindow(h))


def front(h):
    """Brings a window to the front. Windows allows that only to whom the last input came from: an empty one will do."""
    for _ in range(4):
        send(Input(type=0))
        w.SetForegroundWindow(h)
        if until(lambda: w.GetForegroundWindow() == h, 0.4):
            # Windows has put it on top as well. Wine only gives it the keyboard.
            w.SetWindowPos(h, None, 0, 0, 0, 0, 0x13)
            return True
    return False


# ---------------------------------------------------------------------------------------------------- the duck, from outside
ORANGE = (205, 80, 0), (255, 195, 132)
RED = (205, 60, 40), (245, 125, 105)
WOOD = (212, 160, 96), (244, 206, 152)
YELLOW = (236, 180, 30), (255, 228, 110)
STAGE = (58, 110, 165)
GROUND = tuple(v - 4 for v in STAGE), tuple(v + 4 for v in STAGE)


def standing(px, box):
    """Where its beak and its feet are in a picture of the screen, told by their colour, as people do; none if it does not
    stand there."""
    m, wide = mask(px, *ORANGE), box.w
    # On the last day of a year, and on the first of the next, a red calendar stands beside it, on orange feet of its own.
    red = mask(px, *RED)
    frame = [x for x in range(wide) if red[x::wide].count(1) >= 30]
    if frame and frame[-1] - frame[0] > 20:
        rod = (frame[-1] - frame[0]) // 5
        a, b = max(0, frame[0] - rod), min(wide, frame[-1] + rod)
        m = b"".join(m[y : y + a] + bytes(b - a) + m[y + b : y + wide] for y in range(0, len(m), wide))
    runs = []
    for y in range(box.h):
        n = m.count(1, y * wide, y * wide + wide)
        if n >= 5:
            if runs and y - runs[-1][1] <= 4:
                runs[-1][1], runs[-1][2] = y, runs[-1][2] + n
            else:
                runs.append([y, y, n])
    runs = [r for r in runs if r[2] >= 80]
    if len(runs) < 2:
        return None
    # Its tuft has that colour, too, and so have labels beside what it says. The beak is the lowest that is not small.
    feet, large_ = runs[-1], max(r[2] for r in runs[:-1])
    beak = [r for r in runs[:-1] if r[2] > 0.3 * large_][-1]

    def across(r):
        part = m[r[0] * wide : (r[1] + 1) * wide]
        return [x for x in range(wide) if part[x::wide].count(1)]

    b, f = across(beak), across(feet)
    u = (feet[1] - (beak[0] + beak[1]) / 2) / 1.15
    if u < 40 or len(f) < 2:
        return None
    # Between its feet there is a gap, unless it has turned a little or lifts one: then they touch, half and half.
    middle = (f[0] + f[-1]) / 2
    gap = max(range(1, len(f)), key=lambda i: f[i] - f[i - 1])
    if f[gap] - f[gap - 1] < 2 or abs((f[gap] + f[gap - 1]) / 2 - middle) > 0.2 * u:
        gap = next(i for i, x in enumerate(f) if x > middle)
    x, y = box.l + (f[0] + f[-1]) / 2, box.t + feet[1] - 0.02 * u
    toes = [(box.l + round((a + b) / 2), box.t + round((feet[0] + feet[1]) / 2)) for a, b in ((f[0], f[gap - 1]), (f[gap], f[-1]))]
    nose = box.l + round((b[0] + b[-1]) / 2)
    # Something above its head or at its side has that colour, too: taken for the beak it would make the duck twice as large,
    # and every click a miss. Its feet tell: they never stand that close together, or that far apart.
    if not 0.42 * u < toes[1][0] - toes[0][0] < u or abs(nose - x) > 0.6 * u:
        return None
    # So have its nest, and the chicks that look on when it plays. Its belly is white.
    lap = [min(px[i : i + 3]) for row in range(round(feet[1] - 0.8 * u), round(feet[1] - 0.3 * u), 4)
           for i in range((row * wide + max(0, round(x - box.l - 0.4 * u))) * 4, (row * wide + min(wide, round(x - box.l + 0.4 * u))) * 4, 16)]
    if sum(v > 140 for v in lap) < 0.7 * len(lap):
        return None
    return SimpleNamespace(x=x, y=y, u=u, beak=(nose, box.t + round((beak[0] + beak[1]) / 2)), feet=toes,
                           spot=lambda dx, dy: (round(x + dx * u), round(y - dy * u)))


class Letters(C.Structure):
    _fields_ = [("size", C.c_long * 5), ("kind", C.c_byte * 8), ("face", C.c_wchar * 32)]


class Looks(C.Structure):
    """How the frames, bars and menus of Windows look (NONCLIENTMETRICSW)."""

    _fields_ = [("size", W.UINT), ("a", C.c_int * 5), ("caption", Letters), ("b", C.c_int * 2), ("small", Letters), ("c", C.c_int * 2),
                ("menu", Letters), ("status", Letters), ("words", Letters), ("d", C.c_int)]


def dress():
    """English Windows puts Chinese words together from two sets of letters. A computer that is thrown away after this gets the one
    that Chinese Windows has: then the pictures show what people there will see."""
    if not os.environ.get("GITHUB_ACTIONS") or not (Path(os.environ["SystemRoot"]) / "Fonts" / "msyh.ttc").exists():
        return False
    v = Looks(size=C.sizeof(Looks))
    if not w.SystemParametersInfoW(0x29, v.size, C.byref(v), 0):
        return False
    for l in (v.menu, v.status, v.words, v.caption):
        l.face = "Microsoft YaHei UI"
    return bool(w.SystemParametersInfoW(0x2A, v.size, C.byref(v), 2))


class Duck:
    """The program as people have it before them: a process, two windows, a picture."""

    NAME = "GAGA.exe"

    def __init__(self, exe):
        self.exe, self.pid, self.process, self.body, self.air, self.hub = exe, 0, None, None, None, None
        # "睡着" or "出门": its menu is another one then. Only to be known where nobody can read menus.
        self.how = ""

    def launch(self, *args):
        subprocess.Popen([str(self.exe), *args]) if args else double_click(self.exe)

    def start(self, *args):
        """Starts it, and says when (seconds of our clock): asked for, begun, its window up."""
        old, asked = set(programs(self.NAME)), now()
        self.launch(*args)
        new = until(lambda: set(programs(self.NAME)) - old, 15, 0.002)
        if not new:
            raise RuntimeError("程序没有启动起来")
        self.adopt(new.pop())
        until(self.up, 10, 0.001)
        return SimpleNamespace(asked=asked, began=self.times()[0], up=now() if self.up() else None)

    def come(self, *args):
        """Starts it, and lets it say hello, which takes up to four seconds."""
        t = self.start(*args)
        time.sleep(4)
        self.look(8)
        return t

    def adopt(self, pid):
        """This one is it from now on."""
        self.how = ""
        if self.process:
            w.CloseHandle(self.process)
        self.pid, self.process = pid, w.OpenProcess(0x100C11, 0, pid)
        if not until(self.find, 25, 0.002):
            raise RuntimeError("进程在，25 秒里没有建出窗口")
        hall.follow(pid)

    def quit(self):
        """GAGA --quit. The seconds until it was gone."""
        if not programs(self.NAME):
            return None
        t = now()
        self.launch("--quit")
        gone = now() - t if self.ended(8) else None
        # The one that has passed the word on takes a moment longer. Begun beside it, the next one might be told to go, too.
        until(lambda: not programs(self.NAME), 5, 0.02)
        return gone

    def find(self):
        mine = [a for a in windows() if a.pid == self.pid]
        layered = [a for a in mine if a.ex & 0x80000]
        body, air = [a.h for a in layered if not a.ex & 0x20], [a.h for a in layered if a.ex & 0x20]
        hub = [a.h for a in mine if a.kind == "GAGA.duck"]
        if body and air and hub:
            self.body, self.air, self.hub = body[0], air[0], hub[0]
            return True

    def up(self):
        return bool(w.IsWindowVisible(self.body))

    def alive(self):
        return bool(self.process) and w.WaitForSingleObject(self.process, 0) == 258

    def ended(self, secs):
        return w.WaitForSingleObject(self.process, int(secs * 1000)) == 0

    def at(self):
        return rect_of(self.body)

    def holds(self):
        """Has it got hold of the mouse? It has from the moment it feels a press until the button is up again."""
        g = Gui(size=C.sizeof(Gui))
        w.GetGUIThreadInfo(w.GetWindowThreadProcessId(self.body, None), C.byref(g))
        return g.mouse == self.body

    def raised(self):
        """Has it the rights of an administrator? One that people have double-clicked has not."""
        t, n, yes = C.c_void_p(), C.c_uint(), C.c_uint()
        w.OpenProcessToken(self.process, 8, C.byref(t))
        w.GetTokenInformation(t, 20, C.byref(yes), 4, C.byref(n))
        w.CloseHandle(t)
        return bool(yes.value)

    def freeze(self, yes):
        (w.NtSuspendProcess if yes else w.NtResumeProcess)(self.process)

    def times(self):
        """When it began (seconds of our clock), and the seconds of processor time it has used."""
        born, dead, kernel, user = (C.c_ulonglong() for _ in range(4))
        w.GetProcessTimes(self.process, C.byref(born), C.byref(dead), C.byref(kernel), C.byref(user))
        wall = C.c_ulonglong()
        w.GetSystemTimePreciseAsFileTime(C.byref(wall))
        return now() - (wall.value - born.value) / 1e7, (kernel.value + user.value) / 1e7

    def used(self):
        m, n = Memory(), W.DWORD()
        # The longest form is known to newer Windows only; it holds what Task Manager shows.
        for size in (C.sizeof(Memory), C.sizeof(Memory) - 2 * C.sizeof(C.c_size_t)):
            m.size = size
            if w.K32GetProcessMemoryInfo(self.process, C.byref(m), size):
                break
        w.GetProcessHandleCount(self.process, C.byref(n))
        cycles = C.c_ulonglong()
        w.QueryProcessCycleTime(self.process, C.byref(cycles))
        return SimpleNamespace(at=now(), cpu=self.times()[1], cycles=cycles.value, own=m.page / 2**20, most=m.most_page / 2**20, shown=m.own_set / 2**20,
                               handles=n.value, gdi=w.GetGuiResources(self.process, 0), user=w.GetGuiResources(self.process, 1))

    def see(self):
        """Where it stands; none if it does not."""
        if not self.up():
            return None
        p = shoot(self.at().grow(4))
        return standing(p.px(), p.box)

    def look(self, secs=5.0):
        """The same, once it stands still: after a pinch it plays a little scene, and at times it takes a walk. Its size has
        to stay as well: just landed, it is half as high for a moment."""
        last = None

        def still():
            nonlocal last
            was, last = last, self.see()
            return was and last and abs(was.x - last.x) + abs(was.y - last.y) + abs(was.u - last.u) < 0.04 * last.u and last

        f = until(still, secs, 0.1) or last
        if not f:
            raise RuntimeError(f"看不到它好好站着（窗口{'在' if self.up() else '不在'}，{self.at()}）")
        return f


def speed():
    """How many cycles Windows counts for a thread that is busy for a second; none if it does not count them. Others may
    have been in between: the most of several tries."""
    a, b, best = C.c_ulonglong(), C.c_ulonglong(), 0
    for _ in range(8):
        w.QueryThreadCycleTime(w.GetCurrentThread(), C.byref(a))
        t = time.perf_counter()
        while time.perf_counter() - t < 0.03:
            pass
        w.QueryThreadCycleTime(w.GetCurrentThread(), C.byref(b))
        best = max(best, (b.value - a.value) / (time.perf_counter() - t))
    return best


def share(a, b):
    """How much of one core it took between two looks at it, in percent, and the words for that. Windows books a whole tick
    of its clock to whoever runs just then: who is awake for two milliseconds at a time is often missed, or pays for others.
    The cycles are exact."""
    booked = 100 * (b.cpu - a.cpu) / (b.at - a.at)
    if WINE:
        return None, "Wine 说不出别的程序用了多少处理器"
    exact = 100 * (b.cycles - a.cycles) / (b.at - a.at) / beat if beat else booked
    return exact, f"合一个核的 {exact:.2f}%" + (f"（按处理器走过的周期算；系统记的账是 {booked:.2f}%）" if beat else "（系统记的账）")


def toil():
    """All cores together since the computer was switched on: how long they worked, and how long they could have."""
    idle, kernel, user = (C.c_ulonglong() for _ in range(3))
    w.GetSystemTimes(C.byref(idle), C.byref(kernel), C.byref(user))
    # What Windows itself takes has the idle time in it.
    every = kernel.value + user.value
    return every - idle.value, every


def light(own, limit=25):
    """Is it as small as it ought to be (MB)? And the words for that. In Wine it carries a part of Wine."""
    return (None, f"要 {limit} MB 以内；Wine 自己要占一份，不算数") if WINE else (own <= limit, f"要 {limit} MB 以内")


class Meter(threading.Thread):
    """Looks twice a second at how much the duck takes while something is played."""

    def __init__(self):
        super().__init__(daemon=True)
        self.seen, self.over = [duck.used()], threading.Event()
        self.start()

    def run(self):
        while not self.over.wait(0.5):
            self.seen.append(duck.used())

    def say(self, words, limit=25):
        """And has it given back what it took? (It does so within four seconds.) A little stays: what Windows loads for a
        menu, a sound, a font is loaded once and kept (`often` does the same thirty times, and there nothing may grow)."""
        self.over.set()
        self.join()
        a, b = self.seen[0], duck.used()
        time.sleep(5)
        c, (cpu, much), most = duck.used(), share(a, b), max(u.own for u in [*self.seen, b])
        ok, limit = light(most, limit)
        book.check(ok, f"{words}，私有内存最高 {most:.1f} MB（{limit}），之前 {a.own:.1f} MB，之后 {c.own:.1f} MB；处理器：{much}", cpu=cpu, most=most)
        more = c.handles - a.handles, c.gdi - a.gdi, c.user - a.user
        book.check(more[0] <= 90 and max(more[1:]) <= 16, f"{words}，之后多占着的：句柄 {more[0]:+}，GDI {more[1]:+}，USER {more[2]:+}（第一次用到时装一次，要 90、16、16 以内；反复用涨不涨看「反复」那一步）")


def around(f, left=2.0, right=2.0, up=3.5, down=0.35):
    """The part of the screen around the duck, in duck units: those of the program. What is measured here comes out a little
    smaller. (What it says reaches up to 3.3 above its feet when it leaps, and on its own up to 2.8.)"""
    return Rect(*f.spot(-left * 1.05, up * 1.05), *f.spot(right * 1.05, -down * 1.05)).within(desk())


class Pad:
    """Notepad, full of dots: the program people are working in."""

    def __init__(self, r):
        old = {a.h for a in windows()}
        double_click(Path(os.environ["SystemRoot"]) / "System32" / "notepad.exe")
        self.h = until(lambda: next((a.h for a in windows() if a.kind == "Notepad" and a.shows and a.h not in old), None), 12, 0.05)
        if not self.h:
            raise RuntimeError("记事本没有打开")
        self.pid = about(self.h).pid
        self.place(r)
        inner = [a for a in windows(self.h) if "edit" in a.kind.lower()]
        self.edit, self.kind = (inner[0].h, inner[0].kind) if inner else (None, "")
        ask(self.edit, 0xC, 0, C.create_unicode_buffer("\r\n".join(["." * 100] * 40)))

    def place(self, r):
        w.SetWindowPos(self.h, None, r.l, r.t, r.w, r.h, 0x14)
        time.sleep(0.15)

    def text(self):
        b = C.create_unicode_buffer(9000)
        ask(self.edit, 0xD, 9000, b)
        return b.value

    def caret(self):
        v = ask(self.edit, 0xB0)
        return None if v is None else v & 0xFFFF


# ---------------------------------------------------------------------------------------------------- menus and icons
# Wine keeps the words of other programs' menus to itself. For it they stand here, as far as they are needed ("": a gap):
# the lines from the top, and those from the bottom upwards. What is between them comes and goes. While it sleeps or is
# away some are others (see `Duck.how`).
# What they can do together: those with a line of their own, and whether there are others behind "一起做". (As the core has it:
# acts/together/mod.rs, `READY`.)
DEEDS, MORE = ["健身", "读书"], True


class Deed(namedtuple("Deed", "name words cross")):
    """One thing they do together: its name in the code, its line in the menu, and where its little cross stands (in units of
    its size, from the middle between its feet: right, up)."""


TOGETHER = [Deed("gym", "健身", (1.35, 2.05)), Deed("read", "读书", (1.30, 1.95)), Deed("hide", "捉迷藏", (1.30, 1.95)),
            Deed("work", "上班", (1.30, 1.95)), Deed("bath", "洗澡", (1.35, 2.05)), Deed("belly", "画肚皮", (1.55, 2.45))][: len(DEEDS) + 4 * MORE]
ROWS = {
    "": (["心情", "感觉", "", "喂它", "一起玩", *DEEDS, *["一起做"] * MORE, "举个牌", "哄它睡"], ["退出", "隐藏", "", "怎么玩", "设置"]),
    "睡着": (["心情", "感觉", "", "叫醒它", "喂它"], ["退出", "隐藏", "", "怎么玩", "设置"]),
    "出门": (["去哪儿了", "", "喊它一声"], ["退出", "隐藏", "", "怎么玩", "设置"]),
    "喂它": (["甜玉米"], []),
    "一起玩": (["跳绳", "接零食"], []),
    "一起做": ([d.words for d in TOGETHER if d.words not in DEEDS], []),
    # (The last of these only from 25 December to 5 January, and around the spring festival.)
    "举个牌": (["去吃饭了", "去开会了", "马上回来", "在忙", "摸鱼中", "下班了", "", "新年好"], ["复制成图片", "把牌子收起来"]),
    "设置": ([], ["时光机", "", "开机时叫我"]),
    "时光机": (["假装三小时没理它", "假装三天没理它", "假装天黑了", "假装天亮了", "假装要跨年了"], ["回到现在"]),
    "时光机出门": (["假装它该到家了"], ["回到现在"]),
}


def menus():
    return [a for a in windows() if a.kind == "#32768" and a.shows and a.pid == duck.pid]


def lines(menu, name=""):
    """What stands in a menu, and where. `name`: the line it has come out of."""
    m, out = ask(menu.h, 0x1E1), []
    if WINE:
        for words, y, way_ in zip(ROWS.get(name + duck.how, ROWS[name]), (menu.at.t + 3, menu.at.b - 3), (1, -1)):
            for text in words:
                y, last = y + way_ * (17 if text else 9), y
                out.append(SimpleNamespace(text=text, grey=False, ticked=False, at=Rect(menu.at.l, min(y, last), menu.at.r, max(y, last))))
        return out
    for i in range(max(0, w.GetMenuItemCount(m)) if m else 0):
        b, r = C.create_unicode_buffer(200), W.RECT()
        w.GetMenuStringW(m, i, b, 200, 0x400)
        s = w.GetMenuState(m, i, 0x400)
        w.GetMenuItemRect(None, m, i, C.byref(r)) or w.GetMenuItemRect(menu.h, m, i, C.byref(r))
        out.append(SimpleNamespace(text=b.value, grey=bool(s & 3), ticked=bool(s & 8), at=Rect(r.left, r.top, r.right, r.bottom)))
    return out


def pick(menu, words, name=""):
    """Chooses the line that begins with these words: with the mouse, or with the keys if its place cannot be told."""
    all_ = [l for l in lines(menu, name) if l.text]
    i = next((i for i, l in enumerate(all_) if l.text.startswith(words)), None)
    if i is None:
        close_menu()
        raise RuntimeError(f"菜单里没有「{words}」，只有：{'、'.join(l.text for l in all_)}")
    x, y = all_[i].at.x, all_[i].at.y
    if menu.at.has(x, y):
        return click(x, y)
    # A menu that a key has opened has its first line chosen already.
    for _ in range(i + (not name)):
        key(DOWN)
        time.sleep(0.04)
    key(ENTER)


def unfold(menu, words, name=""):
    """Opens the menu behind a line of this one."""
    there = {a.h for a in menus()}
    pick(menu, words, name)
    new = until(lambda: next((a for a in menus() if a.h not in there), None), 2)
    if not new:
        close_menu()
        raise RuntimeError(f"「{words}」没有展开")
    time.sleep(0.3)
    return new


def open_menu(at=(0.15, 0.45), spot=None):
    """With a click on the duck where it stands, or on a spot of the screen; or on what a function finds, each time anew."""
    for _ in range(2):
        click(*(spot() if callable(spot) else spot or duck.look().spot(*at)), RIGHT)
        if m := until(menus, 4):
            time.sleep(0.3)
            return m[0]
        book.note("右键点了一下，4 秒里没有出来菜单")
    raise RuntimeError("右键菜单没有出来")


def close_menu():
    for _ in range(4):
        if not menus():
            return True
        key(ESC)
        until(lambda: not menus(), 0.3)
    return not menus()


def choose(*path):
    """Through the open menu, to the line that begins with the last of these words."""
    menu, name = menus()[0], ""
    for words in path[:-1]:
        menu, name = unfold(menu, words, name), words
    pick(menu, path[-1], name)


class Id(C.Structure):
    _fields_ = [("size", W.DWORD), ("window", C.c_void_p), ("id", W.UINT), ("guid", C.c_byte * 16)]


def icon_at():
    """Where Windows says that the icon beside the clock is. None: there is none."""
    r, i = W.RECT(), Id(window=duck.hub, id=1)
    i.size = C.sizeof(Id)
    return Rect(r.left, r.top, r.right, r.bottom) if w.Shell_NotifyIconGetRect(C.byref(i), C.byref(r)) == 0 else None


class Reader:
    """Reads the names of buttons, as programs for the blind do. Only the functions that are used, by their number."""

    def __init__(self):
        w.CoInitializeEx(None, 0)
        self.it = C.c_void_p()
        kind = struct.pack("<IHH8B", 0xFF48DBA4, 0x60EF, 0x4201, 0xAA, 0x87, 0x54, 0x10, 0x3E, 0xEF, 0x59, 0x4E)
        what = struct.pack("<IHH8B", 0x30CBE57D, 0xD9D0, 0x452A, 0xAB, 0x13, 0x7A, 0xC5, 0xAC, 0x48, 0x25, 0xEE)
        if w.CoCreateInstance(kind, None, 1, what, C.byref(self.it)) < 0:
            raise OSError("没有读屏接口")

    @staticmethod
    def call(it, n, *args):
        table = C.cast(C.cast(it, C.POINTER(C.c_void_p))[0], C.POINTER(C.c_void_p))
        kinds = [C.c_int if isinstance(a, int) else C.c_void_p for a in args]
        return C.WINFUNCTYPE(C.c_long, C.c_void_p, *kinds)(table[n])(it, *args)

    def names(self, h):
        """All named things in a window: (name, kind, place)."""
        out, root, all_, some = [], C.c_void_p(), C.c_void_p(), C.c_void_p()
        if self.call(self.it, 6, C.c_void_p(h), C.byref(root)) < 0 or not root:
            return out
        self.call(self.it, 21, C.byref(all_))
        if self.call(root, 6, 4, all_, C.byref(some)) >= 0 and some:
            n = C.c_int()
            self.call(some, 3, C.byref(n))
            for i in range(n.value):
                e = C.c_void_p()
                if self.call(some, 4, i, C.byref(e)) < 0 or not e:
                    continue
                words = []
                for f in (23, 30):
                    b = C.c_void_p()
                    self.call(e, f, C.byref(b))
                    words.append(C.wstring_at(b) if b else "")
                    w.SysFreeString(b)
                r = W.RECT()
                self.call(e, 43, C.byref(r))
                if words[0]:
                    out.append((words[0], words[1], Rect(r.left, r.top, r.right, r.bottom)))
                self.call(e, 2)
            self.call(some, 2)
        self.call(all_, 2)
        self.call(root, 2)
        return out


# The window that opens at the little arrow: Windows 11, Windows 10.
ARROW = "TopLevelWindowForOverflowXamlIsland", "NotifyIconOverflowWindow"


def taskbar(open_arrow=False):
    """The names on the taskbar, and those behind its little arrow: (name, kind, place)."""
    read, bar = Reader(), w.FindWindowW("Shell_TrayWnd", None)
    if not bar:
        return []
    all_ = read.names(bar)
    if open_arrow and not any(w.IsWindowVisible(w.FindWindowW(k, None)) for k in ARROW):
        a = next((n for n in all_ if n[2].w > 0 and any(s in n[0].lower() for s in ("hidden", "chevron", "隐藏的图标"))), None)
        if a:
            click(a[2].x, a[2].y)
            until(lambda: any(w.IsWindowVisible(w.FindWindowW(k, None)) for k in ARROW), 1.5)
            time.sleep(0.4)
    for k in ARROW:
        if (h := w.FindWindowW(k, None)) and w.IsWindowVisible(h):
            all_ += read.names(h)
    return all_


def click_icon():
    """Rests on the duck's head beside the clock, and clicks it. Says whether that was what brought it back, and how it was
    found."""
    was = duck.up()

    def done():
        return until(lambda: duck.up() != was, 2.0)

    if r := icon_at():
        click(r.x, r.y)
        if done():
            return True, f"系统说图标在 {r}，点那里就行"
    if not WINE:
        for n in taskbar(open_arrow=True):
            if n[0].startswith("GAGA"):
                move(n[2].x, n[2].y)
                time.sleep(1.2)
                large(shoot(n[2].grow(170, 70)), "tray", "鼠标停在小箭头里的鸭子头上")
                click(n[2].x, n[2].y)
                if done():
                    return True, "图标收在小箭头里，点开箭头再点它"
    # So much for the icon. What it would have said to the program:
    w.PostMessageW(duck.hub, 0x8001, 0, 0x10400)
    return (None, "图标没有点着，替它报了一声「被点了」") if done() else (False, "图标没有点着，替它报信也没有反应")


# ---------------------------------------------------------------------------------------------------- the page
class Book:
    """What was found, step by step."""

    def __init__(self, out):
        self.out, self.steps, self.pictures, self.facts = out, [], 0, {}
        # Kept, because the clock is not always right later on.
        self.day = time.strftime("%Y-%m-%d %H:%M", time.gmtime())
        out.mkdir(parents=True, exist_ok=True)
        # There it stands which steps look at which line of the checklist, and what of it is left for people.
        self.lines = re.findall(r"^\| (\d+) \| ((?:`\w+` ?)+|无) \| (.*?) ?\|$", (HERE / "docs" / "真机检查.md").read_text("utf-8"), re.M)

    def begin(self, name, title):
        self.steps.append({"name": name, "title": title, "began": round(now(), 1), "checks": [], "pictures": []})
        print(f"\n[{now():5.0f} s] {title}")

    def check(self, ok, words, **numbers):
        """True: as it should be. False: it is not. None: could not be tried here."""
        self.steps[-1]["checks"].append({"ok": ok, "words": words, **numbers})
        print("  ", {True: "过    ", False: "不对  ", None: "没测成"}[ok], words)

    def note(self, words, **numbers):
        self.steps[-1]["checks"].append({"ok": "note", "words": words, **numbers})
        print("          ", words)

    def picture(self, name, data, words):
        self.pictures += 1
        file = f"{self.pictures:02}-{name}.png"
        (self.out / file).write_bytes(data)
        self.steps[-1]["pictures"].append({"file": file, "words": words})

    def count(self, ok, names=None):
        return sum(c["ok"] is ok for s in self.steps if names is None or s["name"] in names for c in s["checks"])

    def write(self):
        words = {True: "过", False: "**不对**", None: "没测成", "note": "　"}
        every = [(s, c) for s in self.steps for c in s["checks"]]
        good, bad, gone = (self.count(k) for k in (True, False, None))
        page = [f"# GAGA 真机检查 {self.day} UTC", ""]
        page += [(f"**{bad} 项不对**，{good} 项过" if bad else f"**没有不对的**，{good} 项都过") + f"，{gone} 项没测成。用时 {now() / 60:.1f} 分钟。", ""]
        if bad and (busy := statistics.mean([s["busy"] for s in self.steps if "busy" in s] or [0])) > 90:
            page += [f"整台电脑一直很忙（平均 {busy:.0f}%）：和快慢有关的「不对」先别当真。", ""]
        page += [f"- {k}：{v}" for k, v in self.facts.items()]
        for ok, title, say in ((False, "不对的", ["每一条写的是该有的样子和量到的数；列在这里，就是没有做到。", ""]), (None, "没测成的", [])):
            if some := [f"- {s['title']}：{c['words']}" for s, c in every if c["ok"] is ok]:
                page += ["", f"## {title}", "", *say, *some]
        page += ["", "## 一步一步"]
        for s in self.steps:
            page += ["", f"### {s['title']}（{s.get('secs', 0):.0f} 秒，`--only {s['name']}`；整台电脑忙了 {s.get('busy', 0):.0f}%）", ""]
            page += [f"- {words[c['ok']]}　{c['words']}" for c in s["checks"]]
            for p in s["pictures"]:
                page += ["", f"{p['words']}", "", f"![{p['file']}]({p['file']})"]
        page += ["", "## 对照 docs/真机检查.md", "", "| 条 | 机器看的步骤 | 结果 | 剩给人的 |", "|---|---|---|---|"]
        for n, steps, left in self.lines:
            names = re.findall(r"\w+", steps)
            bad, gone, good = (self.count(k, names) for k in (False, None, True))
            result = "、".join([f"{good} 项过"] * bool(good) + [f"**{bad} 项不对**"] * bool(bad) + [f"{gone} 项没测成"] * bool(gone))
            other = "、".join(s for s in names if s != "无" and all(t["name"] != s for t in self.steps))
            page.append(f"| {n} | {steps} | {result or '没测'}{f'；这一轮没做 {other}' if other else ''} | {left} |")
        (self.out / "report.md").write_text("\n".join(page) + "\n", encoding="utf-8")
        all_ = {"facts": self.facts, "steps": self.steps, "heard": hall.heard[-400:] if hall else [],
                "fronts": [(round(t, 3), a and [a.kind, a.title[:60], a.pid == (duck and duck.pid)]) for t, a in (hall.fronts if hall else [])],
                "blinks": [(round(t, 3), what, "身体" if h == duck.body else "空气" if h == duck.air else "别的") for t, what, h in (hall.blinks if hall else [])]}
        (self.out / "report.json").write_text(json.dumps(all_, ensure_ascii=False, indent=1, default=str), encoding="utf-8")


STEPS = []


def step(name, title, least=5, needs=True, when="usual"):
    """`least`: with fewer seconds left it is not begun. `needs`: the duck, standing there. `when`: in the usual round, or in
    that of `--only play`, for its games and its sleep would not fit into the same ten minutes, or in the short one of `--only
    more`; none: only by its name."""
    return lambda f: STEPS.append(SimpleNamespace(name=name, title=title, least=least, needs=needs, when=when, do=f)) or f


def left():
    return LIMIT - now()


# ---------------------------------------------------------------------------------------------------- what is done
# The version before this one, as people have it, to see how it makes way. The workflow fetches it.
OLDER = HERE / "older" / "GAGA-windows.zip"
book = hall = duck = pad = stage = before = renewal = None
# The same ground as `stage` on the other screens, if there are any.
wings = []
# Cycles in a second of work, as Windows counts them.
beat = 0
# Seconds for all of it. The job at GitHub ends after ten minutes, and everything has to be handed in by then.
LIMIT = 500.0
# Where it keeps what it remembers.
FOLDER = Path(os.environ["APPDATA"]) / "GAGA"
# Where Notepad waits: out of the duck's way, on a screen of 1024 x 768, too.
PLACE = Rect(40, 40, 440, 290)
# Zones without summer time, by their hours ahead of UTC.
ZONES = dict(zip(range(-11, 13), ("UTC-11", "Hawaiian Standard Time", "UTC-09", "UTC-08", "US Mountain Standard Time", "Canada Central Standard Time",
                                  "SA Pacific Standard Time", "SA Western Standard Time", "SA Eastern Standard Time", "UTC-02", "Cape Verde Standard Time", "UTC",
                                  "W. Central Africa Standard Time", "South Africa Standard Time", "Arab Standard Time", "Arabian Standard Time",
                                  "Pakistan Standard Time", "Bangladesh Standard Time", "SE Asia Standard Time", "China Standard Time", "Tokyo Standard Time",
                                  "West Pacific Standard Time", "Central Pacific Standard Time", "UTC+12")))


def run(*words, secs=30):
    """Another program, and what it says."""
    try:
        r = subprocess.run(words, capture_output=True, timeout=secs, stdin=subprocess.DEVNULL, creationflags=0x08000000)
        return r.returncode, (r.stdout + r.stderr).decode("utf-8", "replace").replace("\0", "").strip()
    except (OSError, subprocess.TimeoutExpired) as e:
        return None, str(e)


def shell(script, secs=40):
    return run("powershell.exe", "-NoProfile", "-NonInteractive", "-Command", script, secs=secs)


def value(path, name, root=winreg.HKEY_LOCAL_MACHINE):
    try:
        with winreg.OpenKey(root, path, 0, winreg.KEY_READ | winreg.KEY_WOW64_64KEY) as k:
            return winreg.QueryValueEx(k, name)[0]
    except OSError:
        return None


def values(path):
    """All values of a key of the person."""
    out = {}
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, path) as k:
            for i in range(winreg.QueryInfoKey(k)[1]):
                n, v, _ = winreg.EnumValue(k, i)
                out[n] = v
    except OSError:
        pass
    return out


RUN = r"Software\Microsoft\Windows\CurrentVersion\Run"
APPROVED = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"


def traces():
    """The names in all places where programs leave things: two levels deep, and in the registry."""
    out = set()
    env = {k: Path(os.environ[k]) for k in ("APPDATA", "LOCALAPPDATA", "TEMP", "USERPROFILE", "PROGRAMDATA") if k in os.environ}
    env["程序的文件夹"] = duck.exe.parent
    for k, base in env.items():
        for a in list(base.glob("*")) if base.is_dir() else []:
            out.add(f"%{k}%\\{a.name}")
            try:
                if k != "USERPROFILE" and a.is_dir():
                    out |= {f"%{k}%\\{a.name}\\{b.name}" for b in a.iterdir()}
            except OSError:
                pass
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, "Software") as k:
            out |= {f"HKCU\\Software\\{winreg.EnumKey(k, i)}" for i in range(winreg.QueryInfoKey(k)[0])}
    except OSError:
        pass
    return out | {f"HKCU\\…\\Run：{n}" for n in values(RUN)}


def fronts(since):
    """How often a window of the duck came to the front after that time."""
    return [a for t, a in hall.fronts if t >= since and a and a.pid == duck.pid]


def told():
    """What Windows says about whether people may be disturbed."""
    n = C.c_int()
    w.SHQueryUserNotificationState(C.byref(n))
    words = {1: "没人在", 2: "正忙", 3: "有独占全屏的程序", 4: "在放映", 5: "可以打扰", 6: "刚装好，先别打扰", 7: "有全屏的商店应用"}
    return f"系统说现在{words.get(n.value, '不知道')}"


def local():
    """The clock on the wall: year, month, day of the week, day, hour, minute, second and thousandths. (Python itself goes on
    in the zone in which it was started.)"""
    t = (W.WORD * 8)()
    w.GetLocalTime(t)
    return list(t)


def zone(hour):
    """Moves the computer to a country where it is about that hour now. What time it is there, in minutes after midnight."""
    code, said = run("tzutil", "/s", ZONES[(hour - time.gmtime().tm_hour + 11) % 24 - 11])
    if code:
        book.note(f"时区没有换成（{said[:80]}）")
    return local()[4] * 60 + local()[5]


def quiet():
    """What lies about goes down to the taskbar: it would be in the pictures. Gives what that was."""
    others = [a for a in windows() if a.shows and a.title and not a.ex & 0x80 and a.at.w > 1 and a.kind not in ("Progman", "WorkerW", "Shell_TrayWnd", "real.py")
              and a.pid not in (pad and pad.pid, duck.pid)]
    for a in others:
        # (A dialog has no place there: it would leave its title standing above the taskbar.)
        w.ShowWindow(a.h, 0 if a.kind == "#32770" else 7)
    return others


@step("machine", "这台机器", 20)
def machine():
    global beat
    was, beat = screen(), speed()
    # As large as most people have it. The computers at GitHub begin with a small one.
    if resize(1920, 1080) and was != screen():
        time.sleep(1.5)
    cur = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion"
    name, build, more = value(cur, "ProductName"), value(cur, "CurrentBuild"), value(cur, "UBR")
    cpu = value(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString")
    m = Mode(size=C.sizeof(Mode))
    w.EnumDisplaySettingsW(None, 0xFFFFFFFF, C.byref(m))
    t = now()
    for _ in range(20):
        w.DwmFlush()
    frame = (now() - t) * 50
    sounds = w.waveOutGetNumDevs()
    book.facts["系统"] = f"{name} {value(cur, 'DisplayVersion') or ''} {build}.{more}" + ("（Wine，只是预演）" if WINE else "")
    book.facts["电脑"] = f"{(cpu or '').strip()}，{os.cpu_count()} 线程" + (f"，一秒 {beat / 1e9:.2f} 个 G 周期" if beat else "")
    book.facts["屏幕"] = f"{m.w} x {m.h}{f'（原来是 {was.w} x {was.h}）' if was != screen() else ''}，{m.hz} Hz，缩放 {zoom()}%，每 {frame:.1f} 毫秒合成一次"
    book.facts["声卡"] = f"{sounds} 个"
    book.facts["压缩包"] = f"{ZIP.name}，{ZIP.stat().st_size} 字节，GAGA.exe {duck.exe.stat().st_size} 字节"
    book.check(sounds == 0 or None, "这台机器没有声卡，正好看它会不会出错" if sounds == 0 else f"有 {sounds} 个声音设备，没有声卡的情形测不了")
    book.note(f"{told()}；远程桌面：{'是' if w.GetSystemMetrics(0x1000) else '不是'}；最前面的是{name_of(w.GetForegroundWindow())}")
    shoot(screen()).save("desktop", "开始之前的桌面")
    if dress():
        book.note("系统的菜单和对话框换成了中文 Windows 用的微软雅黑")
    if others := quiet():
        book.note(f"收下去的窗口：{'、'.join(a.kind + '「' + a.title[:30] + '」' for a in others)}")
    at = zone(14)
    book.note(f"为了不赶上它睡觉，把时区换到了下午：本地时间 {at // 60}:{at % 60:02}")


@step("file", "属性里的名字和图标")
def file():
    size = w.GetFileVersionInfoSizeW(str(duck.exe), None)
    b = C.create_string_buffer(size)
    w.GetFileVersionInfoW(str(duck.exe), 0, size, b)
    at, n, said = C.c_void_p(), C.c_uint(), {}
    if w.VerQueryValueW(b, r"\VarFileInfo\Translation", C.byref(at), C.byref(n)):
        lang, page = struct.unpack("<HH", C.string_at(at, 4))
        for k in ("FileDescription", "ProductName", "FileVersion", "CompanyName", "LegalCopyright"):
            if w.VerQueryValueW(b, f"\\StringFileInfo\\{lang:04x}{page:04x}\\{k}", C.byref(at), C.byref(n)):
                said[k] = C.wstring_at(at)
    book.check(said.get("FileDescription") == "GAGA 桌面小鸭", f"任务管理器和属性里的名字：「{said.get('FileDescription')}」", said=said)
    page = Pic(4 * 270 + 10, 290).fill((243, 243, 243))
    page.fill((32, 32, 32), Rect(page.w // 2, 0, page.w, page.h))
    big, small = C.c_void_p(), C.c_void_p()
    w.ExtractIconExW(str(duck.exe), 0, C.byref(big), C.byref(small), 1)
    for x in (10, page.w // 2 + 10):
        w.DrawIconEx(page.dc, x, 20, big, 32, 32, 0, None, 3)
        w.DrawIconEx(page.dc, x + 50, 28, small, 16, 16, 0, None, 3)
        page.put(Pic(100, 60).put(page, 0, 0, 1, Rect(x, 10, x + 100, 70)), x, 80, 3)
    page.save("icon", "图标，大的 32、小的 16，下面是放大三倍；左边亮底，右边暗底")
    book.check(bool(big and small), "exe 里有大小两种图标")


@step("start", "第一次打开", 30)
def start():
    global pad, before
    before = traces()
    pad = Pad(PLACE)
    front(pad.h)
    aside()
    time.sleep(0.5)
    empty, since, was = shoot(screen()), now(), w.GetForegroundWindow()
    t = duck.start()
    if not t.up:
        raise RuntimeError(f"进程在跑，可是 10 秒里没有出现（{told()}）")
    clean = empty.px()

    def there():
        p = shoot(duck.at())
        return changed(p.px(), cut(clean, empty.box, p.box)) > 300 and now()

    seen = until(there, 5, 0.002)
    book.check(bool(seen), f"从双击到看得见：{seen - t.asked:.2f} 秒；其中从进程开始算 {seen - t.began:.2f} 秒", asked=t.asked, began=t.began, up=t.up, seen=seen)
    book.note("这台电脑上每个程序都有管理员权限，它也有；真人双击打开的没有" if duck.raised() else "它没有管理员权限，和真人双击打开的一样")
    film, hatched = birth()
    film.sheet("first-seconds", "第一次见面的头三秒", [i * 0.25 for i in range(12)], scale=0.5)
    if hatched:
        film.strip("hatched", "第一次见面它是一颗蛋。没人碰它，它自己出来", 24, scale=0.5)
        book.check(hatched <= 12, f"没人碰的蛋，{hatched:.1f} 秒后它自己从壳里出来了（要 12 秒以内）")
    f = duck.look(20)
    shoot(screen()).save("first", "打开以后的整个桌面")
    large(shoot(duck.at().grow(30)), "first-large", "同一刻，放大两倍")
    book.check(not fronts(since) and w.GetForegroundWindow() == was, f"出现的时候没有抢走键盘，最前面一直是{name_of(was)}")
    s = free()
    book.check(s.has(f.x, f.y - 5), f"脚站在 {f.x:.0f},{f.y:.0f}，在屏幕的可用范围 {s} 里；一个单位 {f.u:.0f} 像素")
    # In its first minutes it is in a hurry to show all it can do, and goes for walks: not what it is like later, and never
    # where one looks for it. So from here on it is an hour older.
    duck.quit()
    remember(born=float(saved()["born"]) - 3600)
    duck.come()


def birth(acts=()):
    """Its first moments, from when its window is there. A film until its shell has been put away, and how long that took;
    none if there was no egg. (What has just hatched runs after the pointer, and out of the picture.)"""
    r, shell = duck.at(), []

    def tidy(px, box):
        # The shell is a pale green: neither white nor any colour of the duck.
        n = sum(130 < px[i + 2] < px[i + 1] - 12 and px[i + 1] > 170 and abs(px[i + 1] - px[i]) < 30 for i in range(0, len(px), 4 * 7))
        shell.append(n)
        # Things fly about when it bursts. Only what is so four times is true.
        return len(shell) > 30 and all(k < 0.04 * max(shell) for k in shell[-4:])

    # One that has been out for long has a birthday in its file.
    egg = not (FOLDER / "gaga.save").exists() or float(saved().get("born", 0)) <= 0
    film = Film(Rect(r.x - 290, r.b - 400, r.x + 290, r.b + 30), 18, acts, 0.1, tidy)
    return film, film.shots[-4][1] if egg else None


def opaque(box):
    """How opaque each pixel is there, 0 to 255, and the two pictures that tell it. Frozen, the duck is the same in both;
    what a white and a black ground make different is what shows through."""
    shots = []
    duck.freeze(True)
    try:
        for rgb in ((255, 255, 255), (0, 0, 0)):
            hall.paint(stage, rgb)
            time.sleep(0.15)
            shots.append(shoot(box))
    finally:
        duck.freeze(False)
        hall.paint(stage, STAGE)
    a, b = (p.px()[1::4] for p in shots)
    return less(b"\xff" * len(a), less(a, b)), shots


@step("look", "长什么样：透明、边缘、亮底和暗底，哪里点得到", 8)
def look():
    # To the middle: where it stands when it has come for the first time, the taskbar may lie under its window.
    call()
    f = duck.look()
    # What it says lies in the other window, to be clicked through like its shadow. First it finishes.
    until(lambda: not seen_at(Rect(*f.spot(-2.0, 3.2), *f.spot(2.0, 2.3)).within(free())), 8, 0.1)
    r = duck.at()
    box = around(f).join(r).grow(12).within(free())
    solid, shots = opaque(box)
    reach = {(x, y): w.WindowFromPoint(W.POINT(x, y)) == duck.body for y in range(r.t, r.b, 4) for x in range(r.l, r.r, 4) if box.grow(-11).has(x, y)}
    later, _ = opaque(box)
    for p, n, words in zip(shots, ("light", "dark"), ("白底上，放大三倍", "黑底上，放大三倍")):
        large(p, n, words, 3)
    clear, full, wide = solid.count(0), solid.count(255), box.w
    book.check(clear > 0.2 * len(solid) and full > 2000, f"周围 {clear} 个像素全透明，身上 {full} 个全不透明，边缘和影子 {len(solid) - clear - full} 个半透明")
    corners = [solid[(y - box.t) * wide + x - box.l] for x in (r.l + 1, r.r - 2) for y in (r.t + 1, r.b - 2)]
    book.check(not any(corners), f"窗口 {r.w} x {r.h}，四个角{'全透明' if not any(corners) else f'的不透明度（0 到 255）：{corners}'}")
    out = bytearray(shots[1].px())
    for i in range(0, len(out), 4):
        k = solid[i // 4]
        out[i : i + 4] = bytes(min(255, v * 255 // k) for v in out[i : i + 3]) + bytes([k]) if k else b"\0\0\0\0"
    book.picture("cut-out", png(box.w, box.h, out, clear=True), "从两种底色算出来的抠图，背景是真透明的")
    if WINE:
        return book.check(None, "Wine 不分透明不透明，整扇窗都点得到它")

    def kind(solid, x, y):
        """What a spot shows; none if it is too close to something else."""
        at = (y - box.t) * wide + x - box.l
        near = b"".join(solid[at + d * wide - 4 : at + d * wide + 5] for d in (-4, 0, 4))
        if not any(near):
            return "透明"
        if min(near) == 255:
            return "身上"
        # Around its beak, wings and feet it holds on to a click a few pixels further out than anybody can see.
        if b"".join(solid[at + d * wide - 1 : at + d * wide + 2] for d in (-1, 0, 1)) == b"\1" * 9:
            return "边上"
        # Its shadow is in the other window, to be clicked through. Close to a foot that invisible rim may lie on it.
        if y > f.y and min(near) and max(near) < 130 and not any(255 in solid[at + d * wide - 10 : at + d * wide + 11] for d in range(-10, 11, 2)):
            return "影子"

    # Whom would a click reach? Asked at many spots, and those left out that were something else a moment later.
    page, wrong, count = Pic(box.w * 3, box.h * 3).put(shots[0], 0, 0, 3), [], dict.fromkeys(("透明", "影子", "身上", "边上"), 0)
    for (x, y), hit in reach.items():
        k = kind(solid, x, y)
        if k is None or k != kind(later, x, y):
            continue
        count[k] += 1
        if hit != (k in ("身上", "边上")):
            wrong.append((x, y, k))
        px, py = (x - box.l) * 3, (y - box.t) * 3
        page.fill((40, 160, 70) if not hit else (220, 40, 40) if k == "身上" else (240, 150, 0), Rect(px - 2, py - 2, px + 3, py + 3))
    # It breathes and sways between a picture and the question. What looks wrong is asked twice more: wrong is what stays wrong.
    for _again in range(2):
        if wrong:
            now, _ = opaque(box)
            wrong = [(x, y, k) for x, y, _ in wrong if (k := kind(now, x, y)) and (w.WindowFromPoint(W.POINT(x, y)) == duck.body) != (k in ("身上", "边上"))]
    page.save("clicks", "点下去会点到谁：绿点是后面的程序，红点是鸭子，橙点也算点到鸭子（看不见的一圈边，免得差一点点就捏空）")
    book.check(not wrong, f"透明处 {count['透明']} 个点、影子上 {count['影子']} 个点都落到后面的程序，身上 {count['身上']} 个点、看不见的边上 {count['边上']} 个点都落在它身上"
               + (f"；不对的有 {len(wrong)} 个，如 {wrong[:4]}" if wrong else ""))


@step("styles", "任务栏和 Alt+Tab 里没有它")
def styles():
    names = {0x80000: "分层", 0x8: "置顶", 0x80: "工具窗", 0x8000000: "不激活", 0x20: "整窗点得穿", 0x40000: "要上任务栏"}
    for h, who, want in ((duck.body, "身体那扇窗", 0x8080088), (duck.air, "影子爱心那扇窗", 0x80800A8)):
        a = about(h)
        parts = ("", a.ex), ("；少了：", want & ~a.ex), ("；不该有：", a.ex & 0x80C00A8 & ~want)
        words = "".join(head + "、".join(n for bit, n in names.items() if bits & bit) for head, bits in parts if bits)
        book.check(a.ex & 0x80C00A8 == want, f"{who}（{a.kind}）：{words}", ex=hex(a.ex))
    if WINE:
        return book.check(None, "Wine 里没有任务栏和 Alt+Tab")
    all_ = taskbar()
    buttons = [n[0] for n in all_ if "TaskList" in n[1]]
    book.check(not any(b.upper().startswith("GAGA") for b in buttons) if buttons else None,
               f"任务栏上的按钮：{'、'.join(buttons[:20]) or '没读到名字，看图'}", names=[n[:2] for n in all_])
    large(shoot(rect_of(w.FindWindowW("Shell_TrayWnd", None))), "taskbar", "任务栏", 1)
    # Beside the place where the windows come up to choose from.
    s = free()
    bring(s.l + 200, s.b - 60)
    since = now()
    # Holds Alt and presses Tab, takes a picture, and thinks better of it.
    alt = [Input(type=1) for _ in range(2)]
    for k, flags in zip(alt, (0, 2)):
        k.key.vk, k.key.scan, k.key.flags = ALT, w.MapVirtualKeyW(ALT, 0), flags
    send(alt[0])
    try:
        time.sleep(0.05)
        key(TAB)
        time.sleep(0.9)
        shoot(screen()).save("alt-tab", "按住 Alt+Tab 的样子")
        key(ESC)
    finally:
        send(alt[1])
    time.sleep(0.3)
    stays("按 Alt+Tab", since)


def stays(words, since):
    """It should neither have hidden nor blinked."""
    gone = sum(what == "消失" for t, what, _ in hall.blinks if t >= since)
    book.check(duck.up() and not gone, f"{words}：它没有躲，也没有闪" if duck.up() and not gone else f"{words}：它{'闪了' if duck.up() else '不见了'}（窗口消失 {gone} 次）")


def haul(x, y, secs=0.45):
    """Carries it by its belly, so that its feet come down there, about, and lets go."""
    f = duck.look()
    a, b = f.spot(0, 0.45), (round(x), round(y - 0.7 * f.u))
    move(*a)
    time.sleep(0.25)
    down()
    time.sleep(0.08)
    for t, go in way(0, secs, a, b):
        go()
        time.sleep(0.008)
    time.sleep(0.4)
    up()
    time.sleep(0.05)
    aside()


def bring(x, y, secs=0.45):
    """The same, and waits until it stands."""
    haul(x, y, secs)
    time.sleep(0.9)
    return duck.look()


def call():
    """As when people double-click the program once more: it comes to the middle of the screen."""
    w.PostMessageW(duck.hub, 0x8002, 1, 0)
    time.sleep(1)


def near(f, g, much=0.12):
    return abs(f.x - g.x) < much * f.u and abs(f.y - g.y) < much * f.u


@step("carry", "搬到别处；拉 100 像素整只拎起来", 14)
def carry():
    f, s = duck.look(), free()
    a = f.spot(0, 0.45)
    # Further than its flesh gives way: from a hundred pixels on it is lifted.
    goal = (round(s.l + s.w * 0.72), round(s.t + s.h * 0.55))
    move(*a)
    time.sleep(0.3)
    box = around(f, 1.6, 1.6, 3.5, 0.5).join(Rect(goal[0], goal[1], goal[0], goal[1]).grow(round(1.9 * f.u), round(3.0 * f.u))).within(s)
    film = Film(box, 3.0, [(0.2, down), *way(0.3, 0.8, a, goal), (1.6, up)], 0.03)
    film.sheet("carry", "拎着肚子搬到别处，1400 毫秒时松手", [0.2 + i * 0.12 for i in range(20)], 0.2, 5, min(0.5, 420 / box.w))
    aside()
    g = duck.look()
    # It hangs from the fingers by a short band, and lands where it hangs.
    dx, dy = (g.x - goal[0]) / g.u, (g.y - goal[1]) / g.u
    book.check(abs(dx) < 0.5 and 0.2 < dy < 1.9, f"在 {goal} 松手，脚落在 {g.x:.0f},{g.y:.0f}：离手指横 {dx:+.2f}、竖 {dy:+.2f} 个身位（它挂在手指下面，竖着差一个身位上下才对）")
    time.sleep(0.4)
    f = duck.look()
    book.check(near(f, g, 0.06), "放下以后就待在那儿")
    a = f.spot(0.56, 1.08)
    move(*a)
    time.sleep(0.3)
    film = Film(around(f, 1.6, 3.3, 3.5, 1.8), 2.7, [(0.4, down), *way(0.5, 0.35, a, (a[0] + 100, a[1])), (1.35, up)])
    film.sheet("lift", "捏住脸颊拉到 100 像素：拉到头就不再变长，整只被拎过去；950 毫秒时松手",
               [0.4 + i * 0.075 for i in range(18)] + [1.8 + i * 0.13 for i in range(6)], 0.4, 6, 0.6)
    aside()
    g = duck.look()
    book.check(g.x > f.x + 20, f"拉 100 像素：整只跟着过去，松手时正荡着，落在往右 {g.x - f.x:.0f} 像素的地方站好")


# Where to take hold of it (duck units from its feet), how far to pull (pixels), and what that is called.
GRIPS = {
    "cheek": ("捏住脸颊往外拉 60 像素", (0.56, 1.08), 60),
    "belly": ("捏肚子", (0.0, 0.42), 0),
    "wing": ("捏翅膀", (-0.80, 0.56), 0),
    "beak": ("捏嘴", None, 0),
    "foot": ("捏脚", None, 0),
}


@step("pinch", "捏：脸颊、肚子、翅膀、嘴、脚", 38)
def pinch():
    for name, (words, at, pull) in GRIPS.items():
        f = duck.look()
        # What it has said to the last one goes first: words that fade would pass for its answer to this one.
        until(lambda: not seen_at(Rect(*f.spot(-1.9, 3.3), *f.spot(1.9, 2.4)).within(free())), 6, 0.1)
        a = f.beak if name == "beak" else f.feet[1] if name == "foot" else f.spot(*at)
        move(*a)
        time.sleep(0.35)
        press, let, under = 0.75, 1.75 if pull else 1.05, []
        acts = [(press, down), (let - 0.03, lambda: under.append(w.WindowFromPoint(W.POINT(a[0] + pull, a[1])))), (let, up)]
        if pull:
            acts += way(press + 0.12, 0.35, a, (a[0] + pull, a[1]))
        film = Film(around(f, 1.9, 2.1, 3.3, 0.4), let + 1.4, acts)
        aside()
        press, let = film.done[press], film.done[let]
        if pull:
            times = [press + s for s in (-0.02, 0.02, 0.04, 0.07, 0.11, 0.16, 0.22, 0.29, 0.37, 0.46)] + [let - 0.3, let - 0.05]
            times += [let + s for s in (0.02, 0.04, 0.06, 0.08, 0.1, 0.13, 0.16, 0.19, 0.22, 0.26, 0.3, 0.35, 0.4, 0.46, 0.52, 0.6, 0.75, 1.0)]
        else:
            times = [press + s for s in (-0.02, 0.02, 0.04, 0.08, 0.15, 0.28)] + [let + s for s in (0.03, 0.08, 0.15, 0.25, 0.45, 0.8)]
        film.sheet(name, f"{words}：0 毫秒按下，{(let - press) * 1000:.0f} 毫秒松手", times, press, 6, 0.75)
        r = film.answer(press)
        book.check(r.most is not None and r.most < 0.1, f"{words}：" + (f"按下后最多 {r.most * 1000:.0f} 毫秒就有新画面，" if r.most else "没有看出变化，")
                   + (f"{r.plain * 1000:.0f} 毫秒时明显变了样" if r.plain else "之后是慢慢变的"), usual=r.usual, steps=r.steps)
        if pull:
            line = film.outline(a[1])
            rest = [x for t, x in line if t <= press][-1]
            held, after = [x - rest for t, x in line if press < t <= let], [(t - let, x - rest) for t, x in line if t > let]
            # Every time it swings through its old outline, by more than a pixel, is one half of a duang. Later on it
            # moves by itself: it has something to say to that.
            swings, side = 0, 1
            ringing = [x for t, x in after if t < 0.6]
            for x in ringing:
                if x * side < -1:
                    swings, side = swings + 1, -side
            home = next((t for t, x in after if x <= 1), None)
            book.check(max(held) >= 8, f"手拉出去 {pull} 像素，脸颊的边跟着出去 {max(held)} 像素；手上时每秒换 {film.fresh(press, let):.0f} 次画面")
            book.check(home is not None and home < 0.5, f"松手时鼠标在{'它身上' if under[0] == duck.body else '它身外'}，" + ("它没有松开" if home is None else
                       f"{home * 1000:.0f} 毫秒后脸颊缩回原处，最多凹进去 {-min(ringing)} 像素，来回晃 {swings} 次"), outline=[(round((t - press) * 1000), x - rest) for t, x in line])
        time.sleep(0.2)
    book.note(f"精度：每 {film.every():.0f} 毫秒才拍得到一张，所以真的时刻比写的早，最多早这么多；其中一帧是屏幕自己要等的")


def hops(film, colour):
    """All pictures in which what has this colour stands as a whole beside where it stands just before and after: when, and how many
    pixels to the right and down. (Up and down alone it goes by itself: it leaps for joy, and lands softly. And it may sway.)"""
    box, ends = film.box, []
    for s in film.shots:
        m = mask(s[2], *colour)
        rows = [y for y in range(box.h) if m.count(1, y * box.w, (y + 1) * box.w) >= 4]
        columns = [x for x in range(box.w) if m[x :: box.w].count(1) >= 3]
        ends.append((columns[0], columns[-1], rows[-1]) if rows and columns else None)
    out = []
    for i, e in enumerate(ends):
        near = [v for v in ends[max(0, i - 3) : i + 4] if v]
        if e and len(near) >= 5:
            l, r, down = (round(a - statistics.median(v[k] for v in near)) for k, a in enumerate(e))
            if abs(l - r) <= 2 and abs(l + r) >= 6:
                out.append((film.shots[i][1], (l + r) // 2, down))
    return out


@step("still", "一下一下按它的肚子：脚有没有哪一帧跳开", 75, when="more")
def still():
    """Between two presses it comes to rest: whenever another act begins or ends its picture has another size, and so has its window."""
    call()
    f, presses, every = duck.look(), 24, 2.4
    move(*f.spot(0, 0.5))
    time.sleep(2.5)
    # Only its feet: they stay where they are. The smaller the picture, the more of them.
    film = Film(around(f, 0.9, 0.9, 0.16, 0.14), 0.4 + every * presses, [x for i in range(presses) for x in ((0.4 + every * i, down), (0.7 + every * i, up))], every=0.004)
    aside()
    away = hops(film, ORANGE)
    # In Wine a window that gets another size is seen halfway now and then. That is not what is asked here.
    book.check(not away or (None if WINE else False), f"按了 {presses} 下，拍了 {len(film.shots)} 张（每 {film.every():.0f} 毫秒一张）：" + (f"脚跳开过 {len(away)} 次，跳了（往右，往下）" + "、".join(f"{x},{y}" for _, x, y in away[:12]) + " 像素" if away else "脚一次也没有跳开"), hops=away)
    if away:
        i = next(i for i, s in enumerate(film.shots) if s[1] == away[0][0])
        film.sheet("still", "脚跳开的那一张，和它前后各三张", [s[1] for s in film.shots[max(0, i - 3) : i + 4]], cols=7)


def behind(f):
    """Notepad goes under the duck, with its lines of dots behind it. Where the dots are."""
    s = free()
    pad.place(Rect(max(0, round(f.x - 4.2 * f.u)), max(0, round(f.y - 3.4 * f.u)), min(s.r, round(f.x + 2.2 * f.u)), min(s.b, round(f.y + 0.1 * f.u))))
    front(pad.h)
    return rect_of(pad.edit)


def typed_on(words, box, secs, acts=(), every=0.1):
    """A film of what it does, and somebody goes on typing in Notepad all the while."""
    until(lambda: w.GetForegroundWindow() == pad.h, 1.0)
    time.sleep(0.2)
    since, old, times = now(), pad.text().count("f"), [0.3 + i * 0.4 for i in range(int((secs - 0.6) / 0.4))]
    film = Film(box, secs, [*acts, *((t, lambda: write("f")) for t in times)], every)
    until(lambda: pad.text().count("f") - old >= len(times), 0.5)
    lost = old + len(times) - pad.text().count("f")
    book.check(not lost and not fronts(since), f"{words}的 {secs:.0f} 秒里一直在打字：" + (f"丢了 {lost} 个字" if lost else "一个字不少")
               + ("，它没有抢到最前面来" if not fronts(since) else "，它抢到最前面来了"))
    return film


@step("typing", "一边打字一边逗它", 25)
def typing():
    f = duck.look()
    home = behind(f)
    book.check(w.GetForegroundWindow() == pad.h, f"记事本（{pad.kind}）在最前面，鸭子盖在它上面")
    m = f.spot(0, 0.45)
    # People scroll, and the pointer has come to lie on the duck. It takes the first turn, to find out.
    move(*m)
    time.sleep(3.3)
    top = ask(pad.edit, 0xCE)
    for _ in range(5):
        hand(0x800, data=-120 & 0xFFFFFFFF)
        time.sleep(0.1)
    time.sleep(0.3)
    rows = ask(pad.edit, 0xCE) - top
    book.check(rows > 0 or (None if WINE else False), f"鼠标停在它身上滚轮：后面的记事本滚了 {rows} 行")
    aside()
    since, typed = now(), ""

    def types(s, when):
        nonlocal typed
        write(s)
        typed += s
        ok = until(lambda: typed in pad.text(), 1.0, 0.05)
        book.check(bool(ok) and w.GetForegroundWindow() == pad.h, f"{when}，接着打字：{'字都进了记事本，光标没丢' if ok else '字没有进记事本'}")

    # A spot in its window where nothing of it is: above its shoulder.
    r = duck.at()
    spot = (r.l + 5, r.t + 5) if home.has(r.l + 5, r.t + 5) else f.spot(-0.95, 1.75)
    was, under = pad.caret(), about(w.WindowFromPoint(W.POINT(*spot)))
    click(*spot)
    time.sleep(0.15)
    at = pad.caret()
    book.check((under.pid == pad.pid and at != was) or (None if WINE else False),
               f"点它旁边的空白 {spot}（在它的窗口里）：底下是{under.kind}，记事本的光标从第 {was} 个字到了第 {at} 个字")
    if WINE:
        click(home.l + 60, home.t + 40)
        front(pad.h)
    types("aaa", "点过空白")
    click(*m)
    types("bbb", "点过它的肚子")
    move(*m)
    down()
    time.sleep(0.1)
    try:
        types("ccc", "按着它不放")
        for _, go in way(0, 0.3, m, (m[0] - 45, m[1] - 10)):
            go()
            time.sleep(0.008)
        types("ddd", "拉着它不放")
    finally:
        up()
    shoot(around(duck.look(), 4.2, 2.2, 3.4, 0.1)).save("typing", "打字和逗它同时进行之后")
    book.check(not fronts(since), "点它、按它、拉它的时候，它的窗口一次也没有到最前面")
    open_menu()
    during = w.GetForegroundWindow()
    close_menu()
    back = until(lambda: w.GetForegroundWindow() == pad.h, 1.0)
    ours = during and about(during).pid == duck.pid
    book.check(bool(back), f"开着右键菜单时，键盘在{'它那里（哪个程序的菜单都这样）' if ours else name_of(during)}；菜单一关，{'马上还给了记事本' if back else '键盘没有回到记事本'}")
    types("eee", "开关过菜单")
    g = duck.look()
    book.check(near(f, g, 0.3), "打字期间它没有走开")
    # It does not speak while people type, but it shows how it feels.
    open_menu()
    choose("设置", "时光机", "假装三小时没理它")
    film = typed_on("它坐下来叹气", around(g, 2.6, 2.6, 3.5, 0.1), 5.0)
    film.sheet("sighs", "假装三小时没理它：它坐下来叹气，一句话也不说，因为一直有人在打字", [0.3 + i * 0.27 for i in range(18)], scale=0.55)


@step("pointer", "鼠标的样子：一下子移到它身上，再动一点，按住，拎走，移开", 10)
def pointer():
    f = duck.look()
    home = behind(f)
    text, a, shapes = (home.l + 40, home.t + 40), f.spot(0, 0.45), []

    def shape():
        time.sleep(0.3)
        i = Pointer(size=C.sizeof(Pointer))
        w.GetCursorInfo(C.byref(i))
        shapes.append(i.shape)

    move(*text)
    shape()
    # In one jump, as a quick hand does it; and then by a hair.
    move(*a)
    shape()
    move(a[0] + 1, a[1])
    shape()
    down()
    try:
        shape()
        for _, go in way(0, 0.4, a, (a[0] - 130, a[1] - 60)):
            go()
            time.sleep(0.008)
        shape()
    finally:
        up()
    move(*text)
    shape()
    page = Pic(6 * 150, 260).fill((243, 243, 243)).fill((32, 32, 32), Rect(0, 130, 6 * 150, 260))
    for i, h in enumerate(shapes):
        small = Pic(48, 40)
        for y, rgb in ((0, (243, 243, 243)), (130, (32, 32, 32))):
            w.DrawIconEx(small.fill(rgb).dc, 4, 4, w.CopyIcon(h) if h else None, 0, 0, 0, None, 3)
            page.put(small, i * 150 + 3, y + 5, 3)
    page.save("pointer", "鼠标的样子，放大三倍，上亮下暗；从左到右：在记事本上、一下子移到它身上、再动一个像素、按住它、拎着它走、松手移回记事本")
    there, jumped, over, held, going, back = shapes
    if WINE or None in shapes:
        return book.check(None, "系统没有说鼠标是什么样子（Wine 只知道自己程序的）")
    arrow = w.LoadCursorW(None, 32512)
    hand_ = over not in (there, arrow)
    book.check(hand_ and jumped == over, "一下子移到它身上、停住不动：" + ("马上就是张开的小手" if hand_ and jumped == over else
               "还是箭头，要再动一下才换成小手" if hand_ and jumped == arrow else "还是记事本那边的样子，要再动一下才换成小手" if hand_ and jumped == there else "没有换成小手"))
    book.check(hand_ and there == back and over != held == going,
               f"在它身上动一动{'是张开的小手' if hand_ else '还是箭头' if over == arrow else '没有变'}，按住{'换成捏住的小手' if held != over else '没有变'}，"
               f"拎着走{'一直是那只' if going == held else '又变了'}，移开{'是记事本原来的样子' if back == there else '不是记事本原来的样子'}")


@step("menu", "右键菜单", 14)
def menu():
    f = duck.look(8)
    m = open_menu((0.3, 0.5))
    words = [l.text for l in lines(m) if l.text]
    book.check(None if WINE else {"设置", "隐藏", "退出"} <= set(words), "Wine 里读不到菜单上的字" if WINE else f"菜单里有：{'、'.join(words)}")
    # What of it lies beside the menu has to go on living.
    r = around(f, 1.0, 1.0, 2.1, 0.1)
    film = Film(beside(r, m.at), 1.6, every=0.05)
    moves = sum(changed(a[2], b[2]) > 5 for a, b in zip(film.shots, film.shots[1:]))
    book.check(moves >= 5, f"菜单开着的时候它还在动：1.6 秒里拍 {len(film.shots)} 张，{moves} 次有变化")
    large(shoot(m.at.join(r).grow(12)), "menu", "右键菜单，放大两倍")
    for title, name in (("喂它", "food"), ("设置", "settings")):
        if title in words:
            inner = unfold(m, title)
            shoot(m.at.join(inner.at).grow(12)).save(f"menu-{name}", f"展开「{title}」：{'、'.join(('✓' if l.ticked else '') + l.text for l in lines(inner, title) if l.text)}")
    close_menu()
    open_menu((0.3, 0.5))
    s = free()
    click(s.l + 30, s.t + 30)
    book.check(bool(until(lambda: not menus(), 1.5)), "点别处，菜单就关了")
    # The click that closes it may land on the duck; that is no poke.
    m = open_menu((0.3, 0.5))
    a = f.spot(-0.45, 0.62)
    if m.at.has(*a):
        close_menu()
        return book.check(None, "菜单盖住了它，没法点着它关菜单")
    felt, touch = [], [(1.3 + i * 0.02, lambda: felt.append(duck.holds())) for i in range(1, 6)]
    film = Film(around(f, 1.4, 1.4, 2.4, 0.3).join(m.at).within(desk()), 2.0, [(0.5, lambda: move(*a)), (1.3, down), *touch, (1.42, up)])
    aside()
    film.sheet("menu-closed", "点着它的身体关菜单，0 毫秒按下", [1.2 + i * 0.07 for i in range(12)], film.done[1.3], scale=0.8)
    book.check(not menus() and not any(felt), f"点着它的身体关菜单：菜单{'还开着' if menus() else '关了'}，{'可是它当成了捏它' if any(felt) else '不算捏它'}")
    open_menu()
    choose("怎么玩")
    page = until(strangers, 3, 0.05)
    if not page:
        return book.check(False, "「怎么玩」没有打开")
    time.sleep(0.6)
    h, ahead = page[0].h, w.GetForegroundWindow() == page[0].h
    front(h)
    time.sleep(0.2)
    seen = shoot(rect_of(h).grow(12))
    seen.save("help", "菜单里的「怎么玩」")
    # (Wine makes such a page in a way that its own screen does not know of.)
    blank = seen.plain()
    book.check(None if WINE and blank else not blank, "「怎么玩」的那张图上" + ("一个字都没有" if blank else "有字"))
    if WINE:
        # Pages made by Wine do not listen to Esc.
        w.PostMessageW(h, 0x10, 0, 0)
    else:
        key(ESC)
    book.check(bool(until(lambda: not strangers(), 2)), f"「怎么玩」打得开（{'在' if ahead else '不在'}最前面），{'叫它关就关' if WINE else '按 Esc 就关'}")


@step("reads", "菜单开着，它跟着你的鼠标看", 14)
def reads():
    """How high its head is while the mouse stands on a line of its menu, and nothing is chosen."""
    f = duck.look(8)
    # Whatever it has just said hangs above its head, and would count as a part of that.
    sky = Rect(round(f.x - 1.3 * f.u), round(f.y - 3.0 * f.u), round(f.x + 1.3 * f.u), round(f.y - 2.35 * f.u)).within(free())

    def speaks():
        p = shoot(sky)
        return mask(p.px(), *GROUND).count(1) < p.w * p.h

    until(lambda: not speaks(), 9, 0.1)
    m = open_menu((0.3, 0.45))
    rows = [l for l in lines(m) if l.text]
    # (Before there was anything to do together, only what is to eat was to be seen on it.)
    deed = ([*DEEDS, *["一起做"] * MORE] or [None])[0]
    points = [p for p in [("喂它", 0.7), (deed, 2.0), ("隐藏", 4.0)] if p[0]]
    at = {words: next((l.at for l in rows if l.text.startswith(words)), None) for words, _ in points}
    if None in at.values():
        close_menu()
        return book.check(False, f"菜单里少了：{'、'.join(k for k, v in at.items() if not v)}")
    # From line to line as a hand does it; what opens behind a line is on the other side of the menu.
    acts = [(t + i * 0.02, lambda r=at[words], i=i: move(r.x + i - 5, r.y)) for words, t in points for i in range(6)]
    film = Film(around(f, 1.3, 1.3, 2.7, 0.2).join(m.at).within(desk()), 6.4, [*acts, (5.0, lambda: key(ESC)), (5.05, lambda: key(ESC))], every=0.03)

    def top(since, till):
        """Where its head begins in these pictures (the middle one of them): the first row in which there is more than its tuft."""
        ys, wide = [], film.box.w
        # The menu is no part of the duck.
        a, b = (0, min(wide, m.at.l - film.box.l)) if m.at.x > f.x else (max(0, m.at.r - film.box.l), wide)
        for s in film.shots:
            if since <= s[1] <= till:
                ground = mask(s[2], *GROUND)
                ys.append(next((y for y in range(film.box.h) if b - a - ground.count(1, y * wide + a, y * wide + b) > 0.2 * f.u), film.box.h))
        return statistics.median(ys) / f.u if ys else 0.0

    usual, food, work, cold = top(0.45, 0.7), top(1.3, 1.9), top(3.0, 3.9), top(4.5, 5.0)
    film.sheet("reads", f"菜单开着：鼠标停在{'、'.join(f'「{words}」{t} 秒' for words, t in points)}，5.0 秒关上", [0.5, 1.0, 1.5, 1.9, 2.3, 2.8, 3.4, 3.9, 4.2, 4.6, 4.9, 5.2, 5.4, 5.7, 6.0, 6.3], cols=8, scale=0.7)
    book.check(usual - food > 0.04, f"停在「喂它」上，它长高了 {100 * (usual - food):.0f}%（一只鸭子宽算 100%）", grows=round(usual - food, 3))
    if deed:
        book.check(work - usual > 0.08, f"停在「{deed}」上，它缩矮了 {100 * (work - usual):.0f}%", shrinks=round(work - usual, 3))
    book.check(abs(cold - usual) < 0.04, f"停在「隐藏」上，它没有反应（差 {100 * abs(cold - usual):.0f}%）", cold=round(cold - usual, 3))
    close_menu()
    # Its beak and what is above it: a menu that covers that hides all of this.
    hides = m.at.meets(Rect(round(f.x - 0.7 * f.u), round(f.y - 1.8 * f.u), round(f.x + 0.7 * f.u), round(f.y - 1.0 * f.u)))
    book.check(None if WINE and hides else not hides, "菜单开在它的脸旁边，脸整个露着" if not hides else "菜单盖住了它的脸" + ("（Wine 不理会要让开的地方）" if WINE else ""))


def strangers():
    """Windows of the duck that are neither the duck nor its menu."""
    its = programs(duck.NAME)
    return [a for a in windows() if a.pid in its and a.shows and a.kind not in ("GAGA.picture", "#32768") and a.at.meets(desk())]


def dismiss(some):
    """Takes a picture of windows that ought not to be there, and says no to them, or closes them."""
    for a in some:
        shoot(a.at.grow(12)).save("stranger", f"没料到的窗「{a.title}」")
        w.PostMessageW(a.h, 0x111, 7, 0)
        w.PostMessageW(a.h, 0x10, 0, 0)


def beside(r, m):
    """The larger part of a place that a menu leaves free, its shadow aside."""
    a, b = Rect(r.l, r.t, min(r.r, m.l - 2), r.b), Rect(max(r.l, m.r + 12), r.t, r.r, r.b)
    return a if a.w > b.w else b


@step("hide", "隐藏，再找回来", 18)
def hide():
    f = duck.look()

    def away():
        open_menu()
        choose("隐藏")
        t = now()
        gone = until(lambda: not duck.up() and now(), 4, 0.002)
        aside()
        return gone and gone - t

    secs = away()
    if not secs:
        return book.check(False, "点了「隐藏」，4 秒后还在")
    time.sleep(0.2)
    rest = strange(around(f, 1.2, 1.2, 2.4, 0.3).within(free()))
    book.check(rest == 0 and secs < 1, f"点「隐藏」后 {secs:.2f} 秒不见了（要一秒以内），原处{f'还剩 {rest} 个像素' if rest else '干干净净'}")
    ok, how = click_icon()
    g = duck.look(5)
    book.check(ok, f"点托盘里的鸭子头，它回来了：{how}")
    book.check(near(f, g, 0.3), f"回到原处（差 {g.x - f.x:+.0f},{g.y - f.y:+.0f} 像素）")

    def middle(f):
        s = free()
        dx, dy = f.x - (s.l + s.w * 0.5), f.y - (s.t + s.h * 0.62)
        return max(abs(dx), abs(dy)) < 0.3 * f.u, f"离屏幕中间差 {dx:+.0f},{dy:+.0f} 像素"

    # Whoever forgets that it is running starts it once more. It is in sight: it stays where people have put it, and waves.
    f = bring(free().l + 3.2 * g.u, g.y)
    since = now()
    duck.launch()
    film = Film(around(f, 2.0, 2.0, 3.3, 0.4), 3.6, every=0.08)
    film.strip("again", "它站着的时候再双击一次 GAGA.exe", scale=0.5)
    g = duck.look(6)
    moves = sum(changed(a[2], b[2]) > 300 for a, b in zip(film.shots, film.shots[1:]))
    book.check(near(f, g, 0.3) and moves > 5, f"站着的时候再双击一次 GAGA.exe：它{'就在原地' if near(f, g, 0.3) else '跑了'}（差 {g.x - f.x:+.0f},{g.y - f.y:+.0f} 像素），动了 {moves} 次")
    book.check(len(programs(duck.NAME)) == 1 and not strangers() and not fronts(since), "还是只有一只，没有弹窗，也没有抢走键盘")
    # Still not found? Then it has to come.
    duck.launch()
    until(lambda: (g := duck.see()) and middle(g)[0], 6, 0.2)
    ok, words = middle(duck.look(6))
    book.check(ok, f"几秒里又双击一次：它到中间来（{words}）")
    away()
    t = now()
    duck.launch()
    there = until(lambda: duck.up() and now(), 8, 0.005)
    time.sleep(0.5)
    ok, words = middle(duck.look(5))
    book.check(ok, f"藏着的时候再双击一次 GAGA.exe：{there - t:.2f} 秒后站到屏幕中间（{words}）")
    book.check(bool(until(lambda: len(programs(duck.NAME)) == 1, 3)), f"还是只有一只：{len(programs(duck.NAME))} 个进程")
    shoot(screen()).save("called", "再双击一次以后")


def saved():
    """What it remembers: every line of its file, by the first word."""

    def read():
        # In the moment in which it writes there is nothing to be read.
        try:
            return (FOLDER / "gaga.save").read_text("utf-8")
        except OSError:
            return ""

    return dict((l + " ").split(" ", 1) for l in (until(read, 1, 0.02) or "").splitlines())


def remember(**lines):
    """While it is not running: other lines in its file, in the place of those that begin with the same word."""
    file = FOLDER / "gaga.save"
    old = [l for l in file.read_text("utf-8").splitlines() if l.split(" ")[0] not in [*lines, "end"]]
    file.write_text("\n".join([*old, *(f"{k} {v}" for k, v in lines.items()), "end", ""]), "utf-8")


@step("again", "退出，再打开", 35)
def again():
    f, pid = duck.look(), duck.pid
    open_menu()
    choose("退出")
    t, gone, ended = now(), when(lambda: not duck.up(), 3), when(lambda: not duck.alive(), 5)
    Film(around(f), 1.5, every=0.04).strip("bye", "点「退出」之后的一秒半", 12, scale=0.7)
    gone, ended = gone(), ended()
    code = W.DWORD()
    w.GetExitCodeProcess(duck.process, C.byref(code))
    left_over = [a.kind for a in windows() if a.pid == pid]
    # (In Wine the disk takes a moment longer.)
    book.check(bool(ended) and ended - t < (1.2 if WINE else 1) and not left_over,
               f"点「退出」：{(gone or t) - t:.2f} 秒看不见了，{(ended or t) - t:.2f} 秒进程结束（要一秒以内；代码 {code.value}），留下的窗口 {len(left_over)} 扇")
    if not WINE:
        icons = [n[0] for n in taskbar(open_arrow=True) if n[0].startswith("GAGA")]
        key(ESC)
        book.check(not icons, "托盘里的图标也没了" if not icons else f"托盘里还留着：{'、'.join(icons)}")
    s = saved()
    if "x" not in s:
        return book.check(False, "退出以后没有存档")
    book.check("end" in s and abs(float(s["x"]) - f.x) < 0.5 * f.u, f"存档完整，记下的位置 {float(s['x']):.0f},{float(s['y']):.0f}（刚才站在 {f.x:.0f},{f.y:.0f}）")
    t = duck.start()
    Film(around(f, 3.0, 3.0, 3.6, 0.4), 4.4, every=0.1).strip("hello", "再打开，它怎么打招呼", 18, scale=0.45)
    g = duck.look(8)
    book.check(max(abs(g.x - float(s["x"])), abs(g.y - float(s["y"]))) < 0.12 * g.u,
               f"再打开：{t.up - t.asked:.2f} 秒出来（从进程开始算 {t.up - t.began:.2f} 秒），站在 {g.x:.0f},{g.y:.0f}，就是记下的地方")

    secs = duck.quit()
    book.check(secs is not None, "GAGA --quit：" + ("8 秒了还没有结束" if secs is None else f"{secs:.2f} 秒后结束"))
    # Somebody impatient.
    duck.launch()
    duck.launch()

    def pictures():
        return [a for a in windows() if a.kind == "GAGA.picture" and a.shows]

    # The second one asks the first whether it is there, and has not much patience.
    first = until(lambda: w.FindWindowW("GAGA.duck", None), 10, 0.002)
    t = now()
    ask(first, 0, ms=10000)
    deaf = now() - t
    time.sleep(3)
    until(lambda: pictures() and len(programs(duck.NAME)) == 1, 6, 0.1)
    time.sleep(0.5)
    there, pids, asks = pictures(), programs(duck.NAME), strangers()
    said = "".join(k.title for a in asks for k in windows(a.h) if k.kind == "Static")
    book.check(len(pids) == 1 and not asks, f"同时打开两份：剩 {len(pids)} 个进程" + (f"，还弹出一句「{said}」" if asks else "") + f"（先来的那份有了窗口以后，{deaf:.2f} 秒才开始应声）")
    book.check(len({a.pid for a in there}) == 1 and len(there) <= 2, f"屏幕上是一只鸭子的 {len(there)} 扇窗")
    dismiss(asks)
    duck.adopt(there[0].pid)

    g = duck.look(6)
    g = bring(g.x - 1.2 * g.u, g.y - 0.5 * g.u)
    old = saved()
    # Windows waits five seconds for the answers.
    words = ask(duck.hub, 0x11, ms=5000), ask(duck.hub, 0x16, 1, ms=5000)
    s = saved()
    kept = s["x"] != old["x"] and abs(float(s["x"]) - g.x) < 0.3 * g.u
    book.check(words == (1, 0) and kept, f"替系统说「要关机了」：它{'答应了' if words == (1, 0) else f'的回答不对，是 {words}'}，{'并当场存好' if kept else '没有当场存好'}"
               f"（它站在 {g.x:.0f}，存档里的位置从 {float(old['x']):.0f} 改成 {float(s['x']):.0f}）")
    # That is how it ends when the computer goes off.
    end(duck.pid)
    duck.ended(3)
    duck.come()
    h = duck.look()
    book.check(near(g, h, 0.3), f"硬关掉以后再打开：还在原处（差 {h.x - g.x:+.0f},{h.y - g.y:+.0f} 像素）；心情 {float(s['mood']):.0f}，再打开是 {float(saved()['mood']):.0f}")


def version(exe):
    """The version of a program, as its properties show it."""
    size = w.GetFileVersionInfoSizeW(str(exe), None)
    b = C.create_string_buffer(size)
    w.GetFileVersionInfoW(str(exe), 0, size, b)
    at, n = C.c_void_p(), C.c_uint()
    w.VerQueryValueW(b, "\\", C.byref(at), C.byref(n))
    high, low = struct.unpack("<II", C.string_at(at, 16)[8:])
    return high >> 16, high & 0xFFFF, low >> 16


@step("newer", "换新版：旧的开着，双击新的", 45, when="more")
def newer():
    """Somebody has the version before, and it starts with the computer. They unpack the new one somewhere else and double-click it, without
    a thought for the old one. That says goodbye, and the new one stands in its place and knows all it knew. The other way round nothing
    happens: the old one looks after the new one, and goes."""
    new, home = duck.exe, Path(os.environ["USERPROFILE"]) / "GAGA-before"
    if not OLDER.exists():
        return book.check(None, "手上没有上一版的压缩包（--older），换新版没有试")
    shutil.rmtree(home, ignore_errors=True)
    zipfile.ZipFile(OLDER).extractall(home)
    old = next(home.rglob("GAGA.exe"))
    a, b = (".".join(map(str, version(e))) for e in (old, new))
    if version(old) >= version(new):
        return book.check(None, f"手上那个 {a} 不比这个 {b} 旧，换新版没有试")
    was = values(RUN)

    def swap(exe, name, words, secs):
        """Double-clicks that one and watches: a film, and for every picture of it whose windows show the duck."""
        there, box = [], around(duck.look(8))

        def who(*_):
            there.append((now(), {a.pid for a in windows() if a.kind == "GAGA.picture" and a.shows}))

        film = Film(box, secs, [(0.3, lambda: double_click(exe))], 0.01, who)
        film.strip(name, words, 18, scale=0.45, zero=film.done[0.3], since=0.25)
        # The film had its own clock.
        began = there[-1][0] - film.shots[-1][1]
        return [(t - began - film.done[0.3], who) for t, who in there]

    try:
        duck.quit()
        duck.exe = old
        duck.come()
        f = duck.look()
        bring(f.x - 1.2 * f.u, f.y - 0.4 * f.u)
        open_menu()
        choose("设置", "开机时叫我")
        until(lambda: "GAGA" in values(RUN), 2, 0.02)
        aside()
        time.sleep(1)
        f, first, knew = duck.look(8), duck.pid, saved()
        some = swap(new, "newer", f"{a} 开着，双击 {b}", 6)
        left = [p for p in programs(duck.NAME) if p != first]
        last = max((t for t, who in some if first in who), default=None)
        if last is None or last > 5 or len(left) != 1:
            return book.check(False, f"{a} 开着，双击 {b}：六秒后旧的{'还在' if first in programs(duck.NAME) else '走了'}，另外有 {len(left)} 个进程")
        duck.exe = new
        duck.adopt(left[0])
        came = next((t for t, who in some if left[0] in who), None)
        both = [t for t, who in some if len(who) > 1]
        book.check(bool(came) and came < 4 and not both and not strangers(),
                   f"{a} 开着，双击 {b}：旧的 {last:.2f} 秒后走了，新的 {came or 0:.2f} 秒后站在那儿，没有哪一刻是两只" if came and not both
                   else f"{a} 开着，双击 {b}：旧的 {last:.2f} 秒后走，新的{f' {came:.2f} 秒后' if came else '没有'}来；{len(both)} 张画面里有两只", last=last, came=came)
        g = duck.look(8)
        book.check(near(f, g, 0.15), f"站在原来的地方（差 {g.x - f.x:+.0f},{g.y - f.y:+.0f} 像素）")
        line = values(RUN).get("GAGA")
        book.check(line == f'"{new}"', f"开机时叫的是新的那一只：{line}")
        some = swap(old, "older", f"{b} 开着，双击 {a}", 5)
        until(lambda: len(programs(duck.NAME)) == 1, 5, 0.05)
        others = [t for t, who in some if who - {duck.pid}]
        book.check(programs(duck.NAME) == [duck.pid] and not others and not strangers(),
                   f"反过来，{b} 开着时双击 {a}：旧的自己走开，新的留着" if not others else f"反过来，{b} 开着时双击 {a}：有 {len(others)} 张画面里是旧的那只")
        duck.quit()
        knows = saved()
        keys = [k for k in ("born", "size", "volume", "bed", "wake", "meals", "rope", "catch", "jumps", "knows", "sass") if k in knew]
        lost = [k for k in keys if knows.get(k) != knew[k]]
        mood = float(knows["mood"]) - float(knew["mood"])
        book.check(not lost and abs(mood) < 3, f"它记得的事都在：生日、吃过几顿、跳绳和接零食的成绩、设置，{len(keys)} 样一样不差，心情差 {mood:+.1f}" if not lost
                   else f"有几样不一样了：{'、'.join(f'{k} {knew[k].strip()} → {knows.get(k, "没有").strip()}' for k in lost)}")
        duck.come()
        open_menu()
        choose("设置", "开机时叫我")
        until(lambda: "GAGA" not in values(RUN), 2, 0.02)
        book.check(values(RUN) == was, "去掉「开机时叫我」：Run 里和原来一样")
    finally:
        duck.exe = new
        for pid in programs(duck.NAME):
            if pid != duck.pid:
                end(pid)
        shutil.rmtree(home, ignore_errors=True)


@step("autostart", "「开机时叫我」勾上，再去掉", 20)
def autostart():
    was, allowed = values(RUN), values(APPROVED)
    open_menu()
    choose("设置", "开机时叫我")
    until(lambda: "GAGA" in values(RUN), 2, 0.02)
    on, line = values(RUN), f'"{duck.exe}"'
    book.check(on == {**was, "GAGA": line}, f"勾上：当前用户的 Run 里多了一条 GAGA = {on.get('GAGA')}{'' if on.get('GAGA') == line else f'（该是 {line}）'}，别的 {len(was)} 条没动")
    if not WINE:
        inner = unfold(open_menu(), "设置")
        book.check(any(l.text == "开机时叫我" and l.ticked for l in lines(inner, "设置")), "再打开菜单，这一行前面有勾")
        close_menu()
    if "GAGA" in on:
        # As Windows would do it.
        duck.quit()
        old = set(programs(duck.NAME))
        subprocess.Popen(on["GAGA"])
        if new := until(lambda: set(programs(duck.NAME)) - old, 8, 0.01):
            duck.adopt(new.pop())
            new = until(duck.up, 8)
        book.check(bool(new), "照这一行启动，它出来了" if new else "照这一行启动，它没有出来")
        time.sleep(4)
        duck.look(8)
    open_menu()
    choose("设置", "开机时叫我")
    until(lambda: "GAGA" not in values(RUN), 2, 0.02)
    book.check(values(RUN) == was and values(APPROVED) == allowed, "去掉：那一条没了，Run 和任务管理器的开关记录都和原来一样")
    # This one had our rights; from here on it is one that people have started.
    duck.quit()
    duck.come()


def covered(name, words, f, h, uncover, went=lambda: None, s=None):
    """A window covers the whole screen (`s`: that one, or the main one). Does the duck go, does it stay away, does it come back?"""
    s, t = s or screen(), now()
    gone = until(lambda: not duck.up() and now(), 4, 0.002)
    if not gone:
        shoot(s).save(name, f"{words}，它没有走")
        return book.check(False, f"{words}（{told()}）：四秒了它还站着")
    book.check(gone - t < 1.5, f"{words}（{told()}）：{gone - t:.2f} 秒后它不见了")
    went()
    # A message is answered over it, and it gets louder.
    since = now()
    small = hall.window("回一句话", (235, 235, 235), Rect(s.l + 60, s.t + 60, s.l + 420, s.t + 240), 8, 0x80C80000)
    front(small)
    time.sleep(1.5)
    key(0xAF)
    time.sleep(1.0)
    shoot(s).save(name, f"{words}；上面有扇小窗，键盘在小窗里")
    came = [b for b in hall.blinks if b[0] >= since and b[1] == "出现"]
    book.check(not duck.up() and not came, "上面弹出小窗、键盘给了小窗、又按了音量键：它一次也没出来")
    hall.close(small)
    front(h)
    time.sleep(0.6)
    uncover()
    t = now()
    there = until(lambda: duck.up() and now(), 8, 0.002)
    if not there:
        return book.check(False, "全屏结束 8 秒了，它还没回来")
    g = duck.look(6)
    book.check(there - t < 2.5 and near(f, g, 0.3), f"全屏结束 {there - t:.2f} 秒后它回来，离原处 {g.x - f.x:+.0f},{g.y - f.y:+.0f} 像素")


@step("film", "全屏程序来了让开，走了回来", 28)
def film():
    f, s = duck.look(), screen()
    h = hall.window("假装是个游戏", (10, 12, 18), s)
    front(h)
    # Games keep the mouse in a cage, and lose hold of it when others move their windows carelessly.
    cage = Rect(s.l + 40, s.t + 40, s.r - 40, s.b - 40)
    w.ClipCursor(C.byref(W.RECT(*cage)))

    def went():
        r = W.RECT()
        w.GetClipCursor(C.byref(r))
        book.check((r.left, r.top, r.right, r.bottom) == cage, "它躲开的时候，游戏给鼠标围的圈没有松")
        w.ClipCursor(None)
        time.sleep(0.3)
        rest = strange(around(f), (10, 12, 18))
        book.check(rest == 0, f"它站过的地方{f'还剩 {rest} 个像素' if rest else '什么也没留下'}")

    try:
        covered("game", "一扇没有边框、铺满屏幕的窗", f, h, lambda: hall.close(h), went)
    finally:
        w.ClipCursor(None)
    front(pad.h)
    for words, ex in (("显卡浮层那样的一层玻璃盖着屏幕", 0x80008), ("录屏软件那样的一圈框盖着屏幕", 0x80028)):
        since, glass = now(), hall.window("玻璃", (0, 0, 0), s, ex)
        w.SetLayeredWindowAttributes(glass, 0, 2, 2)
        # Such a window does not take the keyboard. Wine gives it to it all the same, a moment later: with that it is a game.
        until(lambda: w.GetForegroundWindow() == glass, 0.5)
        front(pad.h)
        time.sleep(1.4)
        stays(words, since)
        hall.close(glass)


# Something that moves, and fills the screen after a click, as players on pages do.
FILM = """<!doctype html><html lang="zh"><meta charset="utf-8"><title>GAGA 假装的片子</title><style>
html, body { margin: 0; height: 100%; background: #0b1020; color: #9ab; font: 22px sans-serif; overflow: hidden }
i { position: absolute; top: 40%; width: 90px; height: 90px; border-radius: 50%; background: #48c; animation: go 4s infinite alternate linear }
@keyframes go { from { left: 5% } to { left: 85% } }
</style><body onclick="document.documentElement.requestFullscreen()"><i></i>一部假装的片子，点一下就全屏</body></html>"""


@step("browser", "浏览器里全屏放片子", 45)
def browser():
    exe = next((p for home in ("ProgramFiles(x86)", "ProgramFiles") for name in (r"Microsoft\Edge\Application\msedge.exe", r"Google\Chrome\Application\chrome.exe")
                if (p := Path(os.environ.get(home, "C:\\")) / name).exists()), None)
    if not exe:
        return book.check(None, "没有浏览器")
    page, home, s = book.out / "film.html", Path(os.environ["TEMP"]) / "real-browser", free()
    page.write_text(FILM, encoding="utf-8")
    subprocess.Popen([str(exe), f"--user-data-dir={home}", "--no-first-run", "--no-default-browser-check", "--disable-sync", "--new-window", page.as_uri()])
    try:
        h = until(lambda: next((a.h for a in windows() if a.shows and a.kind == "Chrome_WidgetWin_1" and "GAGA" in a.title), None), 25, 0.1)
        if not h:
            raise RuntimeError("浏览器没有打开那一页")
        w.ShowWindow(h, 9)
        w.SetWindowPos(h, None, s.l + 10, s.t + 10, round(s.w * 0.62), round(s.h * 0.62), 0x14)
        time.sleep(1.5)
        front(h)
        r, f = rect_of(h), duck.look()
        y = r.b - 40
        click(r.l + 60 if around(f, 1.3, 1.3, 2.4, 0.3).has(r.x, y) else r.x, y)
        if not until(lambda: rect_of(h) == screen(), 3, 0.01):
            front(h)
            key(F11)
        if not until(lambda: rect_of(h) == screen(), 3, 0.01):
            raise RuntimeError("浏览器没有变成全屏")

        def uncover():
            key(ESC)
            until(lambda: rect_of(h) != screen(), 3)

        covered("browser", f"{'Edge' if 'edge' in exe.name else 'Chrome'} 里的片子全屏", f, h, uncover)
    finally:
        run("taskkill", "/F", "/IM", exe.name)
        time.sleep(0.5)
        shutil.rmtree(home, ignore_errors=True)


def pokes(f):
    """Takes hold of its belly for a moment. Does it feel that, and let go again?"""
    move(*f.spot(0, 0.45))
    time.sleep(0.3)
    down()
    felt = until(duck.holds, 0.5)
    up()
    free_again = until(lambda: not duck.holds(), 0.5)
    aside()
    time.sleep(1.2)
    return bool(felt and free_again)


@step("windows", "最大化、Win+Tab、只剩桌面；别的程序动它的窗口", 28)
def others():
    f, since = duck.look(), now()
    w.ShowWindow(pad.h, 3)
    time.sleep(1.4)
    if rect_of(pad.h).w > free().w - 30:
        stays("记事本最大化", since)
    else:
        book.check(None, "记事本没有最大化")
    w.ShowWindow(pad.h, 9)
    if WINE:
        book.check(None, "Wine 里没有 Win+Tab 和 Win+D")
    else:
        since = now()
        key(WIN, TAB)
        time.sleep(1.5)
        shoot(screen()).save("win-tab", "按 Win+Tab")
        key(ESC)
        time.sleep(0.6)
        stays("按 Win+Tab", since)
        since = now()
        key(WIN, ord("D"))
        time.sleep(2.0)
        shoot(screen()).save("desk", "按 Win+D，只剩桌面")
        stays(f"按 Win+D 只剩桌面（最前面是{name_of(w.GetForegroundWindow())}，{told()}）", since)
        book.check(pokes(duck.look(6)), "在空桌面上捏得着它")
        key(WIN, ord("D"))
        time.sleep(1.2)
        stays("再按一次 Win+D", since)
        front(pad.h)
    r, t = duck.at(), now()
    w.SetWindowPos(duck.body, None, r.l - 70, r.t - 50, 0, 0, 0x15)
    far = duck.at()
    back = until(lambda: abs(duck.at().l - r.l) < 24 and abs(duck.at().t - r.t) < 24 and now(), 2, 0.002)
    went = abs(far.l - r.l) > 30
    book.check(bool(back) if went else None, f"别的程序把它的窗口挪走（从 {r.l},{r.t} 到 {far.l},{far.t}）：" + (f"{back - t:.2f} 秒后它自己回来" if back else "两秒了还没有回来")
               if went else "别的程序挪不动它的窗口")

    def tone():
        x, y = duck.look(6).spot(0, 0.5)
        px = shoot(Rect(x - 4, y - 4, x + 4, y + 4)).px()
        return [sum(px[i::4]) // 64 for i in (2, 1, 0)]

    was = tone()
    w.SetLayeredWindowAttributes(duck.body, 0, 110, 2)
    time.sleep(1.0)
    after, film = tone(), Film(around(f, 1.2, 1.2, 2.4, 0.3), 1.5, every=0.05)
    moves = sum(changed(a[2], b[2]) > 5 for a, b in zip(film.shots, film.shots[1:]))
    book.check(max(abs(a - b) for a, b in zip(was, after)) < 40 and moves > 2, f"别的程序把它调成半透明：一秒后肚子的颜色 {after}（原来 {was}），还在动（{moves} 次变化）")


def strange(r, rgb=STAGE):
    """How many pixels there are of any other colour. If there are some, everybody should see them."""
    p = shoot(r)
    n = p.w * p.h - mask(p.px(), [v - 4 for v in rgb], [v + 4 for v in rgb]).count(1)
    if n:
        p.save("left-over", f"它走了以后，它站过的地方：{n} 个像素不是底色")
    return n


def resize(wide, high):
    """Another size for the screen. Says whether it has that now."""
    m = Mode(size=C.sizeof(Mode))
    w.EnumDisplaySettingsW(None, 0xFFFFFFFF, C.byref(m))
    if screen()[2:] == (wide, high):
        return True
    m.w, m.h, m.fields = wide, high, 0x180000
    return w.ChangeDisplaySettingsExW(None, C.byref(m), None, 0, None) == 0 and bool(until(lambda: screen()[2:] == (wide, high), 3))


def settle():
    """After the screen has changed. The duck looks twice: at once, and a second and a half later."""
    time.sleep(2.2)
    ground()


@step("screen", "换成 1024 x 768 的小屏幕，再换回来", 28)
def small():
    s = screen()
    f = bring(free().r - 1.5 * duck.look().u, free().b - 60)
    try:
        if not resize(1024, 768) or s.w <= 1024:
            return book.check(None, "这里只有一种大小" if s.w > 1024 else "屏幕本来就这么小，没有大的可换")
        settle()
        g, a = duck.look(6), free()
        book.check(a.has(g.x, g.y - 3) and pokes(g), f"它站在 {s.w} x {s.h} 的右下角（{f.x:.0f},{f.y:.0f}），屏幕换成 1024 x 768：它到了 {g.x:.0f},{g.y:.0f}，在屏幕里面，捏得着")
        m = open_menu()
        inner = unfold(m, "设置")
        unfold(inner, "时光机", "设置")
        all_ = [a.at for a in menus()]
        shoot(screen()).save("small", "1024 x 768，菜单一层一层展开")
        # They have a shadow of a few pixels.
        book.check(len(all_) == 3 and all(screen().grow(8).join(r) == screen().grow(8) for r in all_), f"小屏幕的角落里，{len(all_)} 层菜单都整个在屏幕里")
        close_menu()
    finally:
        resize(s.w, s.h)
        settle()
    g = duck.look(6)
    book.check(near(f, g, 0.3), f"换回 {s.w} x {s.h}：它又站到原来的地方（差 {g.x - f.x:+.0f},{g.y - f.y:+.0f} 像素）")


SCALES = 100, 125, 150, 175, 200, 225, 250, 300, 350, 400, 450, 500


class Monitor(namedtuple("Monitor", "name full free zoom main")):
    """A screen: the name of its socket, all of it, what the taskbar leaves of it, how much larger than usual it shows everything (in
    percent), and whether it is the main one."""


def monitors():
    """All screens there are, the main one first."""
    out = []

    def one(h, *_):
        i, x, y = C.create_string_buffer(struct.pack("<I", 104), 104), C.c_uint(), C.c_uint()
        if w.GetMonitorInfoW(h, i):
            w.GetDpiForMonitor(h, 0, C.byref(x), C.byref(y))
            n = struct.unpack_from("<8iI", i.raw, 4)
            out.append(Monitor(i.raw[40:].decode("utf-16-le").split("\0")[0], Rect(*n[:4]), Rect(*n[4:8]), round(x.value / 0.96), bool(n[8] & 1)))
        return 1

    w.EnumDisplayMonitors(None, None, LIT(one), 0)
    return sorted(out, key=lambda m: not m.main)


def zoom():
    """How much larger than usual the main screen shows everything, in percent."""
    x, y = C.c_uint(), C.c_uint()
    w.GetDpiForMonitor(w.MonitorFromWindow(None, 1), 0, C.byref(x), C.byref(y))
    return round(x.value / 0.96)


def sockets():
    """By the names Windows has for them: what it wants to be told when it is asked about one of the screens. The main one is not always
    the first."""
    n, m = C.c_uint(), C.c_uint()
    if w.GetDisplayConfigBufferSizes(2, C.byref(n), C.byref(m)):
        return {}
    paths, modes = C.create_string_buffer(72 * n.value), C.create_string_buffer(64 * m.value)
    if w.QueryDisplayConfig(2, C.byref(n), paths, C.byref(m), modes, None):
        return {}
    out = {}
    for i in range(n.value):
        which = paths.raw[72 * i : 72 * i + 12]
        said = C.create_string_buffer(struct.pack("<iI12s", 1, 84, which), 84)
        w.DisplayConfigGetDeviceInfo(said)
        out[said.raw[20:].decode("utf-16-le").split("\0")[0]] = which
    return out


def zoom_to(percent, name=None):
    """Sets that, as the settings of Windows do it: there is no official way. `name`: of another screen than the main one. Says whether it
    worked."""
    which = sockets().get(name or monitors()[0].name)
    if not which:
        return False
    # Told in steps from what Windows thinks best: the least one, the one it is, the most.
    said = C.create_string_buffer(struct.pack("<iI12s3i", -3, 32, which, 0, 0, 0), 32)
    if w.DisplayConfigGetDeviceInfo(said):
        return False
    least, _, most = struct.unpack_from("<3i", said.raw, 20)
    step_ = SCALES.index(percent) + least
    if not least <= step_ <= most or w.DisplayConfigSetDeviceInfo(C.create_string_buffer(struct.pack("<iI12si", -4, 24, which, step_), 24)):
        return False
    ok = until(lambda: any(m.zoom == percent and (m.name == name if name else m.main) for m in monitors()), 3)
    settle()
    return bool(ok)


def sizes():
    """All the sizes this screen can have, the smallest first."""
    m, out, i = Mode(size=C.sizeof(Mode)), set(), 0
    while w.EnumDisplaySettingsW(None, i, C.byref(m)):
        out.add((m.w, m.h))
        i += 1
    return sorted(out, key=lambda z: z[0] * z[1])


@step("scale", "缩放调到 200%，按住脸颊来回揉，再不管它", 50)
def scale():
    s, was, f = screen(), zoom(), duck.look()
    # Windows allows only as much as leaves enough room: 1080 lines are too few for 200 %.
    tall = [z for z in sizes() if z[0] >= 1600 and z[1] >= 1200][:1]
    try:
        much = next((p for z, p in [(s[2:], 200), *((z, 200) for z in tall), (s[2:], 175), (s[2:], 150)] if resize(*z) and zoom_to(p)), None)
        if not much:
            return book.check(None, "这台机器换不了缩放")
        g = duck.look(6)
        book.check(abs(g.u / f.u - much / was) < 0.12, f"缩放从 {was}% 换成 {much}%：它大了 {g.u / f.u:.2f} 倍")
        shoot(screen()).save("scale", f"{screen().w} x {screen().h}，缩放 {much}%")
        g = bring(free().x, free().b - 60)
        a = g.spot(0.56, 1.08)
        move(*a)
        time.sleep(0.4)
        rub, t = [], 0.6
        for i in range(8):
            rub += way(t, 0.3, (a[0] + (0 if i == 0 else -40 if i % 2 else 40), a[1]), (a[0] + (40 if i % 2 else -40), a[1]))
            t += 0.3
        film = Film(around(g, 1.9, 1.9, 3.3, 0.3), t + 1.2, [(0.4, down), *rub, (t + 0.1, up)])
        aside()
        film.sheet("rub", f"{much}% 缩放下按住脸颊来回揉，然后松手", [0.4 + i * 0.12 for i in range(30)], 0.4, 6, 75 / much)
        book.note(f"揉的时候每秒换 {film.fresh(0.7, t):.0f} 次画面（拍照每 {film.every():.0f} 毫秒一张，没有显卡，全靠处理器画桌面）")
        duck.look(8)
        a = duck.used()
        time.sleep(12)
        b = duck.used()
        cpu, words = share(a, b)
        book.check(cpu and cpu <= 7, f"{much}% 缩放下不管它 {b.at - a.at:.0f} 秒，处理器：{words}，200% 时要 7% 以内", cpu=cpu)
    finally:
        if zoom() != was:
            zoom_to(was)
        if screen() != s:
            resize(s.w, s.h)
            settle()
    g = duck.look(6)
    book.check(abs(g.u / f.u - 1) < 0.08 and free().has(g.x, g.y - 3), "换回来以后大小和原来一样，在屏幕里")


# ---------------------------------------------------------------------------------------------------- two screens
def on(x, y):
    """The screen with this place on it, or the nearest one."""
    return min(monitors(), key=lambda m: max(m.full.l - x, x - m.full.r + 1, 0) + max(m.full.t - y, y - m.full.b + 1, 0))


class Pair(namedtuple("Pair", "main other line side")):
    """The main screen and the one beside it; where the line between them is, and on which side of it the other one lies (1: right, -1:
    left)."""

    # The far end of the other screen: there nothing follows.
    far = property(lambda s: s.other.full.r if s.side > 0 else s.other.full.l)

    def level(s, k):
        """A height that both of them have: 0 as high up as that goes, 1 as low."""
        t, b = max(s.main.free.t, s.other.free.t), min(s.main.free.b, s.other.free.b)
        return round(t + (b - t) * k)

    def beyond(s, units):
        """So far from the line, in duck units: on the other screen, or, below zero, on the main one."""
        return round(s.line + s.side * units * (s.other if units > 0 else s.main).zoom)

    def stripe(s, m, units=3):
        """What of the one that is not `m` lies next to the line. As long as the duck is at home on `m`, there is nothing to be seen there."""
        o = s.main if m == s.other else s.other
        wide = round(units * o.zoom)
        return (Rect(s.line - wide, o.free.t, s.line, o.free.b) if o.full.r == s.line else Rect(s.line, o.free.t, s.line + wide, o.free.b)).within(o.free)


def pair():
    a, b = monitors()[:2]
    return Pair(a, b, a.full.r, 1) if b.full.l >= a.full.r else Pair(a, b, a.full.l, -1)


def arrange(*places):
    """Every screen (by its name) goes there and is as large as that. All of it is written down first, and then done at once: what is not written
    down is forgotten when a screen comes or goes."""
    for name, x, y, wide, high in places:
        m = Mode(size=C.sizeof(Mode))
        w.EnumDisplaySettingsW(name, 0xFFFFFFFF, C.byref(m))
        m.x, m.y, m.w, m.h, m.fields = x, y, wide, high, 0x180020
        w.ChangeDisplaySettingsExW(name, C.byref(m), None, 0x10000001, None)
    w.ChangeDisplaySettingsExW(None, None, None, 0, None)
    return bool(until(lambda: {m.name: m.full for m in monitors()} == {n: Rect(x, y, x + a, y + b) for n, x, y, a, b in places}, 4, 0.05))


def lay(side, main, other, wide, high, y):
    """The second screen stands on this side of the main one, and is as large as that; both show everything so much larger than usual (percent).
    Says whether all of that is so."""
    here, there = (0, 0, 1920, 1080), (1920 if side > 0 else -wide, y, wide, high)

    def scaled(*all_):
        # (What Windows thinks best for a screen is another thing when that gets another size: so nobody asks before it has that.)
        return all([next(m.zoom for m in monitors() if m.name == name) == percent or zoom_to(percent, name) for name, percent in all_])

    # Windows remembers how things were with these screens, and apart from that how they were with the main one alone: small, as this
    # computer began. So that is put right first, or it would be small again whenever the second one is pulled out.
    name = monitors()[0].name
    plug(False)
    time.sleep(1.5)
    ok = arrange((name, *here)) and scaled((name, main))
    plug(True)
    time.sleep(1.5)
    if len(monitors()) < 2:
        return False
    a, b = (m.name for m in monitors()[:2])
    ok = arrange((a, *here), (b, *there)) and scaled((a, main), (b, other)) and ok
    settle()
    return ok and [m.zoom for m in monitors()] == [main, other]


def plug(yes):
    """The second screen is plugged in, or pulled out: that is, its device is switched on or off. The seconds until Windows has it so; none if
    that does not work."""
    _, said = run("pnputil", "/enum-devices", "/class", "Display")
    device, t = re.search(r"ROOT\\DISPLAY\\\d+", said, re.I), now()
    if device:
        run("pnputil", "/enable-device" if yes else "/disable-device", device[0])
    there = until(lambda: (len(monitors()) > 1) == yes and now(), 12, 0.02)
    return there and there - t


# So many squares, as wide and as high as one duck unit, the whole duck covers when it stands there.
COVERS = 2.71


def unit(f):
    """How many pixels one duck unit has now, told by how much of the screen the duck covers. (How far its beak is from its feet tells that, too, but that
    changes with all it does.)"""
    m = on(f.x, f.y - 5)
    u = m.zoom
    film = Film(Rect(round(f.x - 1.2 * u), max(m.free.t, round(f.y - 2.5 * u)), round(f.x + 1.2 * u), min(m.free.b, round(f.y + 0.25 * u))), 0.5, every=0.1)
    return (statistics.median(shape(s[2], film.box, 24)[0] for s in film.shots) / COVERS) ** 0.5


def where(words, f=None):
    """Writes down where it stands and where its windows are, how much larger than usual Windows shows things there, and how many pixels one duck
    unit has. Before that it may finish what it has to say, and put away what it holds up: now and then it gives itself a mark for a landing."""
    f = f or duck.look(8)
    m = on(f.x, f.y - 5)
    above = Rect(round(f.x - 1.6 * m.zoom), max(m.free.t, round(f.y - 3.5 * m.zoom)), round(f.x + 1.6 * m.zoom), round(f.y - 2.5 * m.zoom))
    if above.h > 0 and seen_at(above):
        until(lambda: not seen_at(above), 6, 0.2)
        f = duck.look(8)
    m, f.unit = on(f.x, f.y - 5), unit(f)
    book.note(f"{words}：脚在 {f.x:.0f},{f.y:.0f}，{'主屏' if m.main else '副屏'}，系统说缩放 {m.zoom}%；一个单位 {f.unit:.0f} 像素；身子那扇窗 {duck.at()}，影子和话泡那扇 {rect_of(duck.air)}")
    return f


def carry_to(x, y, words):
    """Carries it there, and says where it stands then."""
    bring(x, y)
    # (The mark would come only now.)
    time.sleep(0.6)
    return where(words)


def view(name, words):
    """All there is to be seen, on all screens, at half its size."""
    large(shoot(desk()), name, words, 0.5)


def hides():
    return saved().get("edge", "0").strip() != "0"


def stands(m, f):
    """It stands on this screen, and is as large as things are there."""
    return bool(m.free.has(f.x, f.y - 3) and abs(f.unit / m.zoom - 1) < 0.06)


def shape(px, box, much=4):
    """The duck in a picture, however it hangs or swings: how many pixels it has, where their middle is, and how many large pieces of it stand side
    by side with nothing between them. (Stars and hearts that fly about are too small for that.) `much`: what differs less than that from the ground is none of it,
    as its shadow."""
    m, wide = mask(px, [v - much for v in STAGE], [v + much for v in STAGE]), box.w
    cols = [box.h - m[x::wide].count(1) for x in range(wide)]
    n, runs, last = sum(cols), [], -99
    for x, k in enumerate(cols):
        if k >= 3:
            if x - last > 8:
                runs.append(0)
            runs[-1], last = runs[-1] + k, x
    middle = [sum(i * k for i, k in enumerate(some)) / max(1, n) for some in (cols, [wide - m.count(1, i, i + wide) for i in range(0, len(m), wide)])]
    return n, box.l + middle[0], box.t + middle[1], sum(k > 0.12 * n for k in runs)


def cross(p):
    """Carried by its belly over the line between the screens: slowly there, held right on it for two seconds, then by a hand that trembles, on,
    back again, and quickly over once more."""
    a, b, y = p.main.zoom, p.other.zoom, p.level(0.45)
    f = bring(p.beyond(-3.3), y + 0.7 * a)
    grip, here, line, there = f.spot(0, 0.45), (p.beyond(-1.9), y), (p.line, y), (p.beyond(1.9), y)
    acts, at, t, rest = [(0.2, down)], grip, 0.3, {}
    for name, secs, goal, still in (("过去以前", 1.2, here, 1.6), ("停在交界上", 2.0, line, 2.0), ("手在交界上抖", 0, line, 1.6), ("过去以后", 2.0, there, 1.1),
                                    ("退回来", 2.4, here, 1.1), ("一下子又过去", 0.5, there, 1.1)):
        # (It trembles by two pixels, six times a second.)
        acts += way(t, secs, at, goal) if secs else [(t + i / 12, lambda x=p.line + (2 if i % 2 else -2): move(x, y)) for i in range(round(12 * still))]
        rest[name], t, at = (t + secs, t + secs + still), t + secs + still, goal
    top, big, seen, all_ = p.level(0), max(a, b), [], []
    box = Rect(min(here[0], there[0]), max(top, round(y - 2.1 * big)), max(here[0], there[0]), min(p.level(1), round(y + 1.3 * big))).grow(round(1.35 * big), 0)

    def note(*_):
        q = W.POINT()
        w.GetCursorPos(C.byref(q))
        seen.append((now() - began, q.x, q.y, duck.at(), rect_of(duck.air)))

    move(*grip)
    time.sleep(0.3)
    began = now()
    meanwhile([*acts, (t, up)])
    film = Film(box, t + 0.8, every=0.02, enough=note)
    aside()
    # From the moment it hangs there until it is let go.
    for s, (t, x, y, body, air) in zip(film.shots, seen):
        if rest["过去以前"][0] + 0.2 < t < rest["一下子又过去"][1]:
            n, u, v, parts = shape(s[2], box)
            all_.append(SimpleNamespace(t=t, shot=s[1], n=n, parts=parts, at=(x, y), off=(u - x, v - y), body=body, air=air))
    during = lambda name, skip=0.35: [k for k in all_ if rest[name][0] + skip < k.t < rest[name][1]]
    # Taken up it may say something, and that counts as a part of it here. As long as it is silent the window for shadows and words is only beneath it.
    silent = lambda name: [k for k in during(name) if k.air.t > k.at[1]]
    usual = min(statistics.median(k.n for k in silent(name) or during(name)) for name in ("过去以前", "退回来"))
    for k in all_:
        k.u = a * (k.n / usual) ** 0.5
        # 0: as large as on the main screen, 1: as on the other one.
        k.k = (k.u - a) / (b - a) if a != b else 0
    track = [(round(k.t, 3), k.n, k.parts, *(round(v) for v in k.off), *k.body, *k.air) for k in all_]

    torn = [k for k in all_ if k.parts != 1 or k.u < 0.85 * min(a, b)]
    book.check(not torn or (None if WINE else False), f"拎着过去、退回来、又过去，拍了 {len(all_)} 张（每 {film.every():.0f} 毫秒一张）：" + (f"有 {len(torn)} 张不是完整的一只，第一张在 {torn[0].t:.2f} 秒" if torn
               else "每一张里都是完整的一只"), track=track)
    over, turns = False, []
    for k in all_:
        if k.k < 0.3 if over else k.k > 0.7:
            over = not over
            turns.append(k.t)
    ends = [statistics.median(k.u for k in silent(name) or during(name)) for name in rest]
    # Held on the line it stays as large as it was: it is on the other screen when the hand is a little way inside that.
    want = [a, a, a, b, a, b]
    book.check(a == b and None or len(turns) == 3 and all(abs(u / e - 1) < 0.05 for u, e in zip(ends, want)),
               f"一个单位多少像素：" + "，".join(f"{name} {u:.0f}" for name, u in zip(rest, ends)) + f"；大小换了 {len(turns)} 次（过去、退回来、又过去，该是 3 次）")
    # Neither as large as on the one screen nor as on the other: so it is while it grows, and that takes less than half a second.
    for name in ("停在交界上", "手在交界上抖"):
        some = during(name, 0)
        lost = sum(min(abs(k.k), abs(k.k - 1)) > 0.12 for k in some) / len(some) * (rest[name][1] - rest[name][0])
        book.check(lost < 0.6, f"{name}：有 {lost:.1f} 秒大小不上不下（换一次大小用不到半秒，要 0.6 秒以内），最小 {min(k.u for k in some):.0f}、最大 {max(k.u for k in some):.0f}")
    offs = {name: [statistics.median(k.off[i] / k.u for k in silent(name)) for i in (0, 1)] for name in rest if silent(name)}
    middle = [statistics.median(o[i] for o in offs.values()) for i in (0, 1)]
    most = max(abs(o[i] - middle[i]) for o in offs.values() for i in (0, 1))
    book.check(most < 0.12, "身子中间离手（右，下，按它自己的单位）：" + "，".join(f"{name} {x:+.2f},{v:+.2f}" for name, (x, v) in offs.items()) + f"；最多差 {most:.2f}（要 0.12 以内）")
    slow = [k for k in all_ if k.t < rest["退回来"][1]]
    leap = max(max(abs(m.off[i] / m.u - k.off[i] / k.u) for i in (0, 1)) for k, m in zip(slow, slow[1:]))
    book.check(leap < 0.2 or (None if WINE else False), f"慢慢走的时候，从一张到下一张，身子离手最多变 {leap:.2f} 个单位（要 0.2 以内：没有哪一下跳开）")
    for name in rest:
        k = during(name)[-1]
        book.note(f"{name}：手离交界 {k.at[0] - p.line:+} 像素，身子那扇窗 {k.body}，影子和话泡那扇 {k.air}")
    apart = [k for k in all_ if not k.air.grow(8).meets(k.body)]
    book.check(len(apart) <= 0.01 * len(all_), f"两扇窗一起走：影子那扇没挨着身子那扇的有 {len(apart)} 张")
    small = min(0.45, 330 / box.w)
    film.sheet("cross", "拎着慢慢过交界，在交界上停两秒，过去，退回来，一下子又过去", [all_[0].shot + (all_[-1].shot - all_[0].shot) * i / 35 for i in range(36)], 0, 6, small)
    for i, t in enumerate(turns[:3]):
        film.sheet(f"cross-{i + 1}", f"第 {i + 1} 次换大小的前后，每隔 40 毫秒一张", [t - 0.16 + 0.04 * i for i in range(18)], t, 6, small)
    s = rest["手在交界上抖"][0]
    film.sheet("cross-tremble", "停在交界上，手左右抖两个像素，每隔 80 毫秒一张", [s + 0.08 * i for i in range(18)], s, 6, small)
    g = where("又过去以后松手")
    book.check(stands(p.other, g), f"松手以后站在副屏上，一个单位 {g.unit:.0f} 像素（该是 {b}）")


def cheek(f, much=0.75):
    """Pulls its cheek outwards by so many duck units. How far the edge of that goes along (duck units), whether it has felt it, and whether it was left
    standing where it stood."""
    a, felt = f.spot(0.56, 1.08), []
    move(*a)
    time.sleep(0.35)
    film = Film(around(f, 0.2, 2.2, 1.6, -0.3), 1.8, [(0.3, down), *way(0.4, 0.35, a, (a[0] + round(much * f.u), a[1])), (1.2, lambda: felt.append(duck.holds())), (1.3, up)])
    aside()
    line = film.outline(a[1])
    before, held = (statistics.median(x for t, x in line if s < t < e) for s, e in ((0, 0.3), (0.95, 1.25)))
    return (held - before) / f.u, felt[0], near(f, duck.look(8), 0.12)


def lands(p):
    """Let go on the other screen, in the middle of it and at its very bottom, it stands there as large as things are there; and its cheek gives way as
    far as anywhere: by so many of its own units, and not by so many pixels."""
    m, o, y = p.main, p.other, p.level(0.7)
    f = carry_to(m.free.x, y, "主屏中间")
    first = cheek(f)
    g = carry_to(o.free.x, y, "副屏中间")
    book.check(stands(m, f) and stands(o, g), f"主屏 {m.zoom}%、副屏 {o.zoom}%：它一个单位先是 {f.unit:.0f}，拎过去是 {g.unit:.0f} 像素，{g.unit / f.unit:.2f} 倍（该是 {o.zoom / m.zoom:.2f}）")
    second = cheek(g)
    book.check(first[1] and second[1] and first[2] and second[2] and 0.7 < second[0] / max(0.01, first[0]) < 1.4,
               f"捏住脸颊往外拉四分之三个单位：主屏上跟出去 {first[0]:.2f}、副屏上 {second[0]:.2f} 个单位（要差不多），" + ("两回都捏着了，脚没有动" if all(first[1:] + second[1:]) else f"捏着了没有、脚站着没动没有：主屏 {first[1:]}，副屏 {second[1:]}"))
    # The fingers go as low as they can: onto the taskbar, if there is one.
    h = carry_to(o.free.x + 1.5 * o.zoom, o.full.b - 3 + 0.7 * g.u, "手一直放到副屏最下面才松开")
    book.check(stands(o, h), f"手放到副屏最下面才松开：脚在 {h.y:.0f}，副屏的可用范围到 {o.free.b}，一个单位 {h.unit:.0f} 像素")
    view("lands", "放到副屏最下面以后")


def thrown(p):
    """Thrown at the taskbar of the other screen, it flies there and comes to stand above that: it never leaps, and is as large as things are there."""
    o, u = p.other, p.other.zoom
    f = bring(o.free.x - 3.5 * u, p.level(0.5))
    a = f.spot(0, 0.45)
    high, far = (a[0] + round(0.3 * u), a[1] - round(1.2 * u)), (a[0] + round(3 * u), o.full.b - 2)
    move(*a)
    time.sleep(0.3)
    # The hand lets go in the middle of its way, where it is fastest.
    film = Film(Rect(round(f.x - 1.5 * u), round(f.y - 3.5 * u), round(f.x + 7 * u), o.free.b).within(o.free), 3.4, [(0.2, down), *way(0.3, 0.4, a, high), *way(1.0, 0.6, high, far), (1.39, up)], 0.02)
    aside()
    film.sheet("thrown", "往副屏的任务栏上扔一下（任务栏本身不在图里）", [1.05 + 0.06 * i for i in range(18)], 1.39, 6, min(0.45, 330 / film.box.w))
    # Where it is tells the middle of all that is orange, its beak and its feet: what it says hangs beside it, and is not that.
    track, wide = [], film.box.w
    for s in film.shots:
        m = mask(s[2], *ORANGE)
        cols, rows = [m[x::wide].count(1) for x in range(wide)], [m.count(1, i, i + wide) for i in range(0, len(m), wide)]
        if s[1] > 0.8 and (n := sum(cols)) > 0.02 * u * u:
            track.append((s[1], *(sum(i * k for i, k in enumerate(some)) / n / u for some in (cols, rows))))
    # From one picture to the next it gets no farther than a fast hand would in that time.
    steps = [(((x - k) ** 2 + (y - l) ** 2) ** 0.5, t - q) for (q, k, l), (t, x, y) in zip(track, track[1:])]
    (most, took), ok = max(steps), max(d - 20 * t for d, t in steps) < 0.8 or WINE
    g = where("往副屏的任务栏上扔一下以后", duck.look(8))
    book.check(stands(o, g) and g.x > f.x + 2 * u and ok,
               f"往副屏的任务栏上扔一下：它站在 {g.x:.0f},{g.y:.0f}（可用范围到 {o.free.b}），一个单位 {g.unit:.0f} 像素；从一张到下一张最多挪 {most:.2f} 个单位，那是在 {1000 * took:.0f} 毫秒里" + ("（没有哪一下跳开）" if ok else "，跳得太远"),
               track=[tuple(round(v, 3) for v in k) for k in track])


def unfolds(f, m, words):
    """All three layers of its menu, opened where it stands near the line: every one of them has to be on its own screen. Gives how high a line of it is."""
    top = open_menu((0.3, 0.5))
    high = next(l.at.h for l in lines(top) if l.text)
    unfold(unfold(top, "设置"), "时光机", "设置")
    all_ = [a.at for a in menus()]
    whole = around(f, 1.2, 1.2, 2.3, 0.3)
    for a in all_:
        whole = whole.join(a)
    shoot(whole.grow(20)).save("menus", f"它站在{words}上，离交界不远，菜单一层一层展开")
    close_menu()
    # They have a shadow of a few pixels.
    out = [a for a in all_ if m.full.grow(8).join(a) != m.full.grow(8)]
    book.check(len(all_) == 3 and not out, f"它站在{words}上，离交界不远：{len(all_)} 层菜单" + (f"有伸到外面去的（{'、'.join(map(str, out))}）" if out else "都整个在这块屏里") + f"，一行高 {high} 像素")
    return high


def speaks(p, f, m, words):
    """Somebody starts it once more, and it waves and says something. All that it says has to be on its own screen, too, although one of its wings is on
    the other one."""
    u, said = m.zoom, []
    box = Rect(round(f.x - 3.4 * u), round(f.y - 3.6 * u), round(f.x + 3.4 * u), round(f.y + 0.3 * u)).within(desk())
    sky = Rect(box.l, box.t, box.r, round(f.y - 2.4 * u))
    # Whoever starts it once more within twelve seconds has not found it: then it would come to the middle. That is why this waits before it tries again.
    for wait in (0, 9):
        time.sleep(wait)
        duck.launch()
        film = Film(box, 4.2, every=0.06)
        # What it says hangs above its head. It is white, and nothing else gets that high: but for its tuft, which is thin.
        for s in film.shots:
            white = mask(cut(s[2], box, sky), (228, 222, 206), (255, 255, 255))
            said += [sky.l + x for x in range(sky.w) if white[x :: sky.w].count(1) > 0.2 * u]
        if said:
            break
    film.strip("speaks", f"它站在{words}上，离交界不远，再双击一次 GAGA.exe：它招手，说一句", 12, 6, min(0.5, 320 / box.w))
    a, b = (min(said), max(said) + 1) if said else (0, 0)
    book.check(m.full.l <= a and b <= m.full.r if said else None, f"它站在{words}上说话：" + (f"话泡从 {a} 到 {b}，" + ("整个在这块屏里" if m.full.l <= a and b <= m.full.r else f"伸到交界（{p.line}）那边去了") if said else "没有看见话泡"))


def talks(p):
    """Where it stands so close to the line that a part of it is on the other side: its words and its menu."""
    high = []
    for m, k, words in ((p.main, -0.6, "主屏"), (p.other, 0.6, "副屏")):
        f = carry_to(p.beyond(k), p.level(0.75), f"{words}上，离交界 0.6 个单位")
        # (First its words and then its menu, and then the other way round: so there is enough time between one start and the next.)
        for do in (lambda: speaks(p, f, m, words), lambda: high.append(unfolds(duck.look(8), m, words)))[:: 1 if m.main else -1]:
            do()
    a, b = high[1] / high[0], p.other.zoom / p.main.zoom
    book.check(None if WINE else abs(a / b - 1) < 0.15, f"菜单的字跟着屏幕的缩放走：副屏上的一行是主屏上的 {a:.2f} 倍高（该是 {b:.2f}）")


def flush(m, side, part, name, words, acts=()):
    """While it slips behind the edge of this screen (`side`: 1 the right one, -1 the left one), and while it comes out, the edge cuts it off, and nothing else
    does. If its picture ended a little before that, a strip of the desktop would flash up between the two; and it has to be there in every picture, for its
    window gets another size all the time. `part`: what it takes of the screen there."""
    u, far, gaps = m.zoom, m.full.r if side > 0 else m.full.l, []
    film = Film(Rect(far, part.t, far, part.b).grow(u, 0).within(m.full), 2.4, acts, 0.004)
    b = film.box
    for s in film.shots:
        bare = mask(s[2], [v - 16 for v in STAGE], [v + 16 for v in STAGE])
        high = [b.h - bare[x :: b.w].count(1) for x in (range(b.w) if side < 0 else range(b.w - 1, -1, -1))]
        k = next((i for i, n in enumerate(high) if n), b.w)
        # (Cut off: much of it begins from one column to the next. What is round begins little by little.)
        gaps.append(k if k == b.w or high[k] > 0.45 * u else 0)
    # Once it is out it may have gone farther than that.
    while gaps and gaps[-1] == b.w:
        gaps.pop()
    worst = [s[1] for n, s in sorted(zip(gaps, film.shots), key=lambda k: -k[0])[:18] if n > 1]
    film.sheet(name, f"{words}：贴着屏幕边的那一条" + ("，离屏幕边最远的几张" if worst else ""), worst or [0.1 + 0.12 * i for i in range(18)], 0, 9)
    # So many of them in a row at most: for so long at a time it is seen.
    row = max(map(len, "".join(" x"[n > 1] for n in gaps).split()), default=0)
    told = (f"有 {sum(n > 1 for n in gaps)} 张它没有贴着屏幕边，或者整只不见了：露出的桌面最宽 {max(gaps)} 像素，一次最长 {row * film.every():.0f} 毫秒" if row
            else "它张张都在，一直贴着屏幕边，中间没有露出桌面" if gaps else "一张里也没有它")
    book.check(bool(gaps) and not row, f"{words}：拍了 {len(film.shots)} 张，{told}")


def tuck(p, look=False):
    """Carries it to the far end of the other screen and lets go. What is to be seen of it when it has hidden there: of the duck itself, that is, and
    not of what it says. `look`: how it gets there is looked at as well."""
    haul(p.far - p.side * 14, p.level(0.7))
    if look:
        flush(p.other, p.side, corner(p), "slips", "它溜到副屏最外侧的边后面去")
    until(hides, 8, 0.1)
    time.sleep(2)
    return peeps(p, 14) or seen_at(corner(p))


def corner(p):
    """The far end of the other screen, as much of it as the duck takes where it hides and where it stands about before."""
    u, y = p.other.zoom, p.level(0.7)
    return Rect(p.far, round(y - 2.6 * u), p.far, round(y + 0.6 * u)).grow(round(3.4 * u), 0).within(p.other.free)


def peeps(p, secs):
    """What is to be seen of it once it hides there: half a face. None if it does not within that time."""
    u = p.other.zoom
    half = lambda: (r := seen_at(corner(p))) and r.w < 1.25 * u and r.h < 2.35 * u and r
    r = until(half, secs, 0.2)
    if r:
        # It may still be on its way behind the edge.
        time.sleep(1.2)
    return r and until(half, 3, 0.2) or r


def brim(p):
    """Let go right beside the line, on the one side and on the other, it stays there: behind that is no edge. At the far end of the other screen is
    one: there it hides, and one click brings it back."""
    for k, m, words in ((-0.35, p.main, "主屏"), (0.35, p.other, "副屏")):
        # (From some way off: over a short way a hand only pulls at it, and does not lift it.)
        haul(p.beyond(7 * k), p.level(0.7))
        time.sleep(0.9)
        f = bring(p.beyond(k), p.level(0.7), 1.2)
        time.sleep(3)
        g, hidden = duck.see(), hides()
        ok = bool(g) and near(f, g, 0.25) and not hidden
        book.check(ok and m.full.grow(round(0.15 * m.zoom)).has(g.x, g.y - 3), f"放在交界旁边，{words}这一侧：" + ("它跑去躲起来了" if hidden else f"它就站在那儿，离交界 {(g.x - p.line) * p.side:+.0f} 像素（往副屏那边算），没有躲" if ok else "它没有好好站着"))
        if g:
            where("那时候", g)
            shoot(around(g, 2.5, 2.5, 2.8, 0.5)).save("line", f"放在交界旁边，{words}这一侧，三秒以后")
    r = tuck(p, True)
    if not r or not hides():
        view("far", "推到副屏最外侧松手以后")
        return book.check(False, f"推到副屏最外侧松手：它没有躲（看得见的在 {r}）")
    u, end_ = p.other.zoom, r.r if p.side > 0 else r.l
    shoot(r.grow(round(1.5 * u), round(0.6 * u)).within(p.other.full)).save("far", "推到副屏最外侧松手：躲出去，只露半张脸")
    book.check(end_ == p.far and r.w < 1.5 * u, f"推到副屏最外侧松手：躲出去了，只露 {r.w / u:.2f} 个单位宽的半张脸，贴着最外面的边")
    goal, begin = (r.x, round(r.t + r.h * 0.36)), (p.far - p.side * round(4 * u), round(r.t - u))
    move(*begin)
    for _, go in way(0, 0.6, begin, goal):
        go()
        time.sleep(0.008)
    time.sleep(0.2)
    flush(p.other, p.side, corner(p), "pops", "点一下，它从边后面出来", [(0.1, down), (0.17, up)])
    out = until(duck.see, 5, 0.1) and until(lambda: not hides(), 4, 0.1)
    aside()
    g = where("点了一下那半张脸", duck.look(8)) if out else None
    book.check(bool(out) and p.other.free.has(g.x, g.y - 3), "点一下那半张脸，它就整只回到副屏上来了" if out else "点了一下那半张脸，它没有出来")


def plays(p):
    """A game, and its bed, begun close to the line. All that belongs to them has to be on the other screen, where it stands. In the middle of each it is ended and
    begun once more: it is where it was."""
    strip, u = p.stripe(p.other), p.other.zoom
    # (And a little of the other side, to see where something comes from.)
    wide = strip.grow(u, 0).within(p.main.full.join(p.other.full))
    f = carry_to(p.beyond(1.3), p.level(0.78), "副屏上，离交界 1.3 个单位")

    def seen(words, name, acts=()):
        """How far any of it gets onto the main screen while this goes on, and a picture of both. The tip of a wing in full flight may do that, and a bed that
        has just popped up; nothing that lies or stands there may."""
        film = Film(wide, 9.5, acts, 0.08)
        view(name, words)
        over, a_bit = [], round(0.1 * u)
        for s in film.shots:
            # (What is so faint that nobody sees it, as the rim of a shadow, does not count.)
            m = mask(cut(s[2], film.box, strip), [v - 16 for v in STAGE], [v + 16 for v in STAGE])
            cols = [x for x in range(strip.w) if m[x :: strip.w].count(1) < strip.h - 1] if m.count(1) < len(m) else []
            over.append(max((x + 1 if p.side < 0 else strip.w - x for x in cols), default=0))
        if max(over):
            film.sheet(f"{name}-over", f"{words}：有东西伸过交界的时候", [s[1] for n, s in sorted(zip(over, film.shots), key=lambda k: -k[0])[:4] if n], 0, 4)
        book.check(max(over) < a_bit, f"{words}：{len(film.shots)} 张里，主屏靠交界的那一条" + (f"有 {sum(map(bool, over))} 张看得见东西，最远伸过去 {max(over)} 像素（要 {a_bit} 以内：跑得快时的翅膀尖，床弹出来的那一下）" if max(over) else "一直干干净净"))
        # The windows themselves may be larger than what is in them.
        book.note(f"那时候身子那扇窗 {duck.at()}，话泡那扇 {rect_of(duck.air)}")

    def anew(words):
        duck.quit()
        duck.come()
        g = where(f"{words}，退出再打开", duck.look(12))
        book.check(near(f, g, 0.4) and stands(p.other, g), f"{words}，退出再打开：还在副屏原处（差 {g.x - f.x:+.0f},{g.y - f.y:+.0f} 像素），一个单位 {g.unit:.0f} 像素")

    open_menu()
    choose("一起玩", "接零食")
    ends, acts = [(p.beyond(k), round(f.y - 1.4 * u)) for k in (1.5, 7.0)], []
    for i in range(7):
        acts += way(1.5 + 1.6 * i, 1.5, ends[i % 2], ends[1 - i % 2])
    move(*ends[0])
    meanwhile(acts)
    seen("在副屏上接零食，离交界不远", "catch")
    time.sleep(1.6)
    aside()
    anew("接零食接到一半")
    f = duck.look(8)
    open_menu()
    choose("哄它睡")
    on_it = lambda: click(duck.at().x, duck.at().y)
    seen("在副屏上哄它睡，离交界不远", "bed", [(1.6, on_it), (2.2, on_it), (2.5, aside)])
    anew("在床上")


def cleared():
    """When a screen comes or goes Windows brings back windows that were put away, and the ground has to be laid out anew."""
    quiet()
    ground()
    time.sleep(0.4)


def pulls(p, words):
    """The second screen is pulled out while the duck is on it: soon it is on the main one, all of it, and can be taken hold of. Says whether that could be tried."""
    t = now()
    if not plug(False):
        return book.check(None, "那块虚拟的屏幕停不下来")
    m = monitors()[0]
    there = until(lambda: duck.up() and m.full.meets(duck.at()) and now(), 8, 0.02)
    time.sleep(2.5)
    cleared()
    g = where("拔掉以后", duck.look(8))
    felt = pokes(g)
    view("pulled-out", f"{words}的时候拔掉副屏")
    book.check(bool(there) and stands(m, g) and felt, f"{words}，拔掉副屏：" + (f"{there - t:.1f} 秒以内它就在主屏上了，" if there else "8 秒了，它还不在主屏上，") + f"整只站在那儿，{'捏得着' if felt else '捏不着'}，一个单位 {g.unit:.0f} 像素（主屏缩放 {m.zoom}%）")
    return True


def back_in(p, words):
    """And it is put in again. Windows arranges the screens as they were before; how long that took."""
    t = now()
    if not plug(True):
        return book.check(None, "那块虚拟的屏幕装不回来")
    same = until(lambda: [m[1:] for m in monitors()] == [p.main[1:], p.other[1:]] and now(), 6, 0.05)
    time.sleep(2.5)
    cleared()
    view("put-back", f"{words}的时候拔掉，再插上")
    if not same:
        return book.check(None, f"再插上以后 Windows 没有把两块屏摆成原来的样子：{'；'.join(f'{m.full} {m.zoom}%' for m in monitors())}")
    return same - t


def unplugs(p):
    """The second screen is pulled out and put in again, as with a laptop that is taken from its desk and brought back, while the duck stands on it."""
    words = "它站在副屏上"
    f = carry_to(p.other.free.x, p.level(0.6), words)
    if pulls(p, words) and back_in(p, words):
        g = where("再插上以后", duck.look(8))
        book.check(near(f, g, 0.3) and stands(p.other, g), f"再插上副屏：它{'又站到' if near(f, g, 0.3) else '没有回到'}原处（差 {g.x - f.x:+.0f},{g.y - f.y:+.0f} 像素），一个单位 {g.unit:.0f} 像素")


def tucked(p):
    """The same while it hides at the far end. It is where it hid before; but it stands there for a while, and goes back behind the edge when it has nothing
    else to do: that takes up to a minute."""
    words = "它躲在副屏最外侧"
    r = tuck(p)
    if not r or not hides():
        return book.check(None, "它没有躲到副屏最外侧去，这一回没测成")
    if not pulls(p, words) or not back_in(p, words):
        return
    t, g, u = now(), duck.look(8), p.other.zoom
    there, still = abs(g.x - p.far) < 2.5 * u and r.t < g.y < r.b + 0.5 * u, hides()
    book.check(there and still, f"再插上副屏：它整只站在 {g.x:.0f},{g.y:.0f}，{'就在' if there else '不在'}刚才躲着的地方旁边，{'还记得要躲' if still else '忘了要躲'}")
    k = peeps(p, 75)
    book.check(bool(k), f"没人理它，{now() - t:.0f} 秒以后它自己又躲回去了（原来露在外面的是 {r}，现在是 {k}）" if k else f"75 秒了，它还没有躲回去（看得见的在 {seen_at(corner(p))}）")
    view("tucked-again", "再插上以后，等它自己又躲回去")


def filled(p):
    """A film fills one of the screens. If that is the one it stands on it goes, and comes back afterwards; if it is the other one, it stays."""
    dark = lambda m: hall.window("假装是个片子", (10, 12, 18), m.full)

    def drawn(h, m):
        """In two rounds out of eleven this window was in front and had the keyboard, and yet the pictures showed the plain ground in its place. The duck goes
        by what Windows says; but whoever looks at the pictures is to know, and what lies over it by the list of Windows."""
        if seen_at(Rect(m.full.x - 40, m.full.b - 30, m.full.x + 40, m.full.b), (10, 12, 18)):
            shown = [a for a in windows() if a.shows]
            k = next((i for i, a in enumerate(shown) if a.h == h), None)
            order = "看得见的窗里没有它" if k is None else f"在它上面的有 {k} 扇：{'、'.join(a.title or a.kind for a in shown[:k])}"
            book.note(f"那扇铺满的窗在图里看不见。最前面的是{name_of(w.GetForegroundWindow())}；按系统排的上下，{order}")

    f = carry_to(p.other.free.x, p.level(0.6), "它站在副屏上")
    h = dark(p.other)
    front(h)
    covered("film-there", "它站在副屏上，副屏上一扇铺满的窗", f, h, lambda: hall.close(h), lambda: drawn(h, p.other), p.other.full)
    front(pad.h)
    for name, words, k, m in (("film-here", "它站在副屏上，铺满的是主屏", 0, p.main), ("film-beside", "它站在主屏上，铺满的是副屏", 1, p.other)):
        if k:
            bring(p.main.free.x, p.level(0.6))
        since, h = now(), dark(m)
        front(h)
        time.sleep(1.8)
        drawn(h, m)
        view(name, words)
        stays(words, since)
        hall.close(h)
        front(pad.h)


# (What waits for a long time comes last.)
PARTS = [("拎着慢慢过交界", cross), ("放下，捏脸", lands), ("往任务栏上扔", thrown), ("菜单和话泡", talks), ("交界不是边，最外侧才是", brim), ("接零食，上床，退出再打开", plays),
         ("拔掉副屏，再插上", unplugs), ("全屏的窗", filled), ("躲着的时候拔掉副屏，再插上", tucked)]


@step("screens", "两块屏：第二块认得出来吗", 10, when=None)
def screens():
    """The two steps after this one do the rest, each with the screens in another place and with other scalings."""
    for m in monitors():
        book.note(f"{m.name}，{'主屏' if m.main else '副屏'}：{m.full}，可用 {m.free}，缩放 {m.zoom}%")
    book.check(len(monitors()) == 2 or None, f"Windows 认得出 {len(monitors())} 块屏" + ("" if len(monitors()) > 1 else "：没有第二块，后面的都没测成"))


def both(side, main, other, wide, high, y):
    """All of that with the second screen on this side."""

    def whole():
        """Both of them are there, and nothing is in the way: a part that stopped halfway may have left the second one pulled out."""
        if len(monitors()) < 2:
            plug(True)
            time.sleep(2.5)
        cleared()

    def do():
        global PLACE
        if len(monitors()) < 2 or not lay(side, main, other, wide, high, y):
            return book.check(None, "没有第二块屏" if len(monitors()) < 2 else f"两块屏摆不成这样：{'；'.join(f'{m.full} {m.zoom}%' for m in monitors())}")
        # Notepad waits where the main screen has nothing beside it.
        old, s = PLACE, screen()
        PLACE = old if side > 0 else Rect(s.r - old.r, old.t, s.r - old.l, old.b)
        cleared()
        ready()
        view("desk", f"副屏在{'右' if side > 0 else '左'}边，{pair().other.full}，缩放 {other}%；主屏 {main}%")
        for title, part in PARTS:
            if left() < 45:
                book.check(None, f"时间不够，没有做：{title}")
                continue
            t = now()
            book.note(f"—— {title} ——")
            attempt(part.__name__, whole, ready, lambda: part(pair()), tidy)
            book.note(f"（{now() - t:.0f} 秒）")
        PLACE = old

    return do


# People with a laptop have it at 150 % and the large screen beside it at 100 %, or the other way round.
step("screens_right", "两块屏：主屏 100%，右边一块 150%", 60, when="screens")(both(1, 100, 150, 1920, 1080, 0))
step("screens_left", "两块屏：主屏 150%，左边一块更大的 100%", 60, when="screens")(both(-1, 150, 100, 2560, 1440, -360))


class Bar(C.Structure):
    """What one says to the taskbar."""
    _fields_ = [("size", W.DWORD), ("window", C.c_void_p), ("message", W.UINT), ("edge", W.UINT), ("at", W.RECT), ("state", C.c_ssize_t)]


@step("hidebar", "自动隐藏的任务栏", 22)
def hidebar():
    h = w.FindWindowW("Shell_TrayWnd", None)
    if WINE or not h:
        return book.check(None, "Wine 里没有任务栏" if WINE else "没有任务栏")
    b, s = Bar(window=h), screen()
    b.size = C.sizeof(Bar)
    gap = free().b - bring(s.x, free().b + 40).y
    b.state = was = w.SHAppBarMessage(4, C.byref(b))
    try:
        b.state = was | 1
        w.SHAppBarMessage(10, C.byref(b))
        hidden = until(lambda: rect_of(h).t > s.b - 8, 4, 0.05)
        settle()
        book.note(f"设成自动隐藏：任务栏{'缩下去了' if hidden else '没有缩下去'}（{rect_of(h)}）")
        g = bring(s.x, s.b + 40)
        # As far above the edge of the screen as it stands above a taskbar otherwise.
        book.check(g.y > s.b - gap - 8, f"把它放到屏幕最下面：脚在第 {g.y:.0f} 行，离屏幕底边 {s.b - g.y:.0f} 像素（平时离任务栏 {gap:.0f}）")
        shoot(screen()).save("hidebar-down", "任务栏藏着，它站在最下面")
        # Down to the edge, right under its feet.
        x = round(g.x)
        for t, go in way(0, 0.3, (x, s.b - 60), (x, s.b - 1)):
            go()
            time.sleep(0.008)
        t = now()
        out = until(lambda: rect_of(h).t < s.b - 24 and now(), 3, 0.005)
        time.sleep(0.5)
        shoot(screen()).save("hidebar-up", "鼠标移到它脚下的屏幕边上")
        book.check(bool(out) if hidden else None, f"鼠标移到它脚下的屏幕边上：任务栏{f' {out - t:.2f} 秒后照常出来' if out else '没有出来'}")
        aside()
    finally:
        b.state = was
        w.SHAppBarMessage(10, C.byref(b))
        settle()
    g = duck.look(6)
    book.check(g.y <= free().b + 6, f"改回来以后它站在任务栏上面（脚在第 {g.y:.0f} 行，任务栏从 {free().b} 开始）")


@step("explorer", "重新启动资源管理器", 35)
def explorer():
    old = w.FindWindowW("Shell_TrayWnd", None)
    if WINE or not old:
        return book.check(None, "Wine 里没有资源管理器的任务栏" if WINE else "没有任务栏")
    was, since = icon_at(), now()
    for pid in programs("explorer.exe"):
        end(pid)

    def new():
        h = w.FindWindowW("Shell_TrayWnd", None)
        return h != old and h

    if not until(new, 8, 0.05):
        subprocess.Popen(["explorer.exe"])
        if not until(new, 10, 0.05):
            raise RuntimeError("资源管理器没有再起来")
    bar = now()
    icon = until(lambda: icon_at() and now(), 12, 0.05)
    time.sleep(2.5)
    names = [n[0] for n in taskbar(open_arrow=True) if n[0].startswith("GAGA")]
    shoot(screen()).save("explorer", "资源管理器重启以后，小箭头打开着")
    key(ESC)
    # (The taskbar of Windows 10 does not say where an icon is that lies behind the little arrow. The names tell whether it is there.)
    back = f"再过 {icon - bar:.1f} 秒鸭子头也回来了" if icon else "鸭子头也回来了，收在小箭头里" if names else "鸭子头没有回来"
    book.check(bool(icon or names) or (None if not was else False), f"任务栏 {bar - since:.1f} 秒后又有了，{back}")
    book.check(len(names) == 1 if names else None, f"读得到的鸭子头有 {len(names)} 个：{'、'.join(f'「{n}」' for n in names)}")
    stays("资源管理器重启", since)
    front(pad.h)
    book.check(pokes(duck.look(6)), "还捏得着它")


def measure(secs):
    """GAGA --measure: it starts anew, and the first ten seconds do not count. When it was asked for that. Before, the
    computer has to have finished what the last step has made it do."""
    was = toil()

    def calm():
        nonlocal was
        time.sleep(0.5)
        last, was = was, toil()
        return was[0] - last[0] < 0.3 * (was[1] - last[1])

    duck.quit()
    until(calm, 10, 0)
    since, began = now(), time.time()
    duck.start("--measure", str(secs))
    time.sleep(max(0, since + 12 - now()))
    return began


def measured(began):
    """What it has written down, line by line."""
    file = FOLDER / "measure.txt"
    if not until(lambda: file.exists() and file.stat().st_mtime > began, 20, 0.2):
        return []
    time.sleep(0.2)
    return file.read_text("utf-8").splitlines()


@step("idle", "站着不管它一分钟，占多少", 84)
def idle():
    since = now()
    began = measure(60)
    f, a = duck.look(6), duck.used()
    # A picture every two seconds: what it does when nobody asks for anything.
    film = Film(around(f, 3.0, 3.0, 3.0, 0.4), 56, every=2.0)
    b = duck.used()
    film.sheet("alone", "没人理它的一分钟，每两秒一张", [i * 2 for i in range(28)], cols=7, scale=0.4)
    cpu, words = share(a, b)
    book.check(cpu and cpu <= 3, f"从外面量 {b.at - a.at:.0f} 秒，处理器：{words}，要 3% 以内", cpu=cpu)
    ok, limit = light(b.own)
    book.check(ok, f"私有内存 {b.own:.2f} MB，最高 {b.most:.2f} MB（{limit}）；任务管理器里显示 {b.shown:.1f} MB")
    book.note(f"句柄 {a.handles} 到 {b.handles}，GDI 对象 {a.gdi} 到 {b.gdi}，USER 对象 {a.user} 到 {b.user}")
    book.check(not fronts(since), "一分钟里它一次也没有抢过键盘")
    said = measured(began)
    book.check(bool(said), "GAGA --measure 60 写出了 measure.txt" if said else "GAGA --measure 60 没有写出 measure.txt")
    if came := next((float(re.findall(r"[\d.]+", l)[0]) for l in said if l.startswith("启动")), None):
        book.check(None if WINE else came <= 0.5, f"它自己说，从打开到看得见 {came:.2f} 秒（要 0.5 秒以内）")
    for line in said:
        book.note("它自己量的：" + line)


def pretended():
    """The sound cards Windows brings along that need no hardware: by the files that describe its drivers."""
    found, n = [], 0
    for f in (Path(os.environ["SystemRoot"]) / "INF").glob("*.inf"):
        raw = f.read_bytes()
        text = raw.decode("utf-16" if raw[:2] in (b"\xff\xfe", b"\xfe\xff") else "latin-1", "ignore")
        if re.search(r'(?mi)^\s*class\s*=\s*"?media\b', text):
            n += 1
            found += [f.name] * bool(re.search(r"(?mi)^[^;\n]*,\s*root\\", text))
    return found, n


@step("sound", "捏它的时候，多久交给声卡", 40)
def sound():
    if not w.waveOutGetNumDevs():
        found, n = pretended()
        book.note(f"系统自带的声音驱动有 {n} 个，" + (f"不靠硬件的有 {'、'.join(found)}，也许能装出一个假声卡" if found else "没有一个不靠硬件：只用自带的办法装不出声卡，能装的都是别家的驱动"))
        return book.check(None, "没有声卡，它就不报「声音」那一行：要在有声卡的电脑上量")
    began = measure(12)
    f = duck.look(6)
    for _ in range(5):
        pokes(f)
    said = next((l for l in measured(began) if l.startswith("声音")), "")
    book.check(bool(said) and float(re.findall(r"[\d.]+", said)[-1]) <= 40, f"量着的时候捏它五下（最慢要 40 毫秒以内）：{said or '没有「声音」那一行'}")


@step("asleep", "睡着了占多少：白天一次，夜里一次", 90, when="play")
def asleep():
    """Its file tells it to be in bed at this hour. So it sleeps from the first moment on, nothing else gets into the numbers,
    and it can count its own."""
    file = FOLDER / "gaga.save"
    duck.quit()
    was = file.read_text("utf-8")
    try:
        # The lamp beside its bed is lit from six to seven.
        for name, words, hour in (("nap", "白天睡着", 14), ("night", "夜里睡着，床头点着灯", 2)):
            at = zone(hour)
            if not 0 <= at - hour * 60 < 60:
                book.check(None, f"{words}：本地时间是 {at // 60}:{at % 60:02}，换不到 {hour} 点，这一份没量")
                continue
            remember(bed=(at - 60) % 1440, wake=(at + 360) % 1440)
            began = measure(20)
            r, air, a = duck.at(), rect_of(duck.air), duck.used()
            film = Film(r.join(air).grow(6), 18, every=3.0)
            b = duck.used()
            film.sheet(name, f"{words}，每三秒一张", [i * 3 for i in range(6)], cols=3)
            said = measured(began)
            cpu, much = share(a, b)
            book.check(cpu and cpu <= 2, f"{words}，从外面量 {b.at - a.at:.0f} 秒，处理器：{much}，要 2% 以内", cpu=cpu)
            drawn = next((float(re.findall(r"[\d.]+", l)[0]) for l in said if l.startswith("画面")), None)
            book.check(drawn and drawn <= 8, f"{words}，每秒画 {drawn} 张（要 8 张以内）；身体那扇窗 {r.w} x {r.h} 像素，影子和 z 那扇窗 {air.w} x {air.h} 像素")
            ok, limit = light(b.own)
            book.check(ok, f"{words}，私有内存 {b.own:.2f} MB，最高 {b.most:.2f} MB（{limit}）")
            for line in said[1:]:
                book.note("它自己量的：" + line)
            duck.quit()
    finally:
        duck.quit()
        file.write_text(was, "utf-8")
        zone(14)
        duck.come()


def antivirus():
    """The tool of the antivirus program that comes with Windows, the newest one."""
    all_ = (Path(os.environ["ProgramData"]) / r"Microsoft\Windows Defender\Platform").glob("*/MpCmdRun.exe")
    all_ = sorted(all_, key=lambda p: [int(n) for n in re.findall(r"\d+", p.parent.name)], reverse=True)
    return next((str(p) for p in [*all_, Path(os.environ["ProgramFiles"]) / r"Windows Defender\MpCmdRun.exe"] if p.exists()), None)


def renew():
    """It fetches its newest lists, for the last step, while other things are done: half a minute and more. Straight
    from its makers: the service that usually brings them is switched off on that computer."""
    global renewal
    if not renewal and (tool := antivirus()):
        mute = subprocess.DEVNULL
        renewal = subprocess.Popen([tool, "-SignatureUpdate", "-MMPC"], stdin=mute, stdout=mute, stderr=mute, creationflags=0x08000000)
    return renewal


@step("often", "后台在忙的时候；开关菜单三十次，藏起来又出来三十次", 80)
def often():
    # It always comes to the same place.
    call()
    f = duck.look()
    # From here on somebody else is busy, and nothing is judged by the clock any more. How much does that do to the numbers?
    if not WINE and renew():
        time.sleep(2)
        a = duck.used()
        time.sleep(10)
        if renewal.poll() is None:
            book.note(f"后台正在更新病毒库，这时站着不管它 10 秒，处理器：{share(a, duck.used())[1]}。前面各步量数的时候后台没有这件事")
    spot, rows = f.spot(0.15, 0.45), []
    for i in range(31):
        if i % 10 == 0:
            time.sleep(0.6)
            rows.append((i, duck.used()))
        # What comes after this is worth more than a few times more of it.
        if i == 30 or left() < 70:
            break
        click(*spot, RIGHT)
        until(menus, 2)
        close_menu()
        # As if the icon beside the clock was clicked, and then the program started once more.
        w.PostMessageW(duck.hub, 0x8001, 0, 0x10400)
        until(lambda: not duck.up(), 4)
        w.PostMessageW(duck.hub, 0x8002, 1, 0)
        until(duck.up, 4)
        time.sleep(0.2)
    for i, u in rows:
        book.note(f"{i} 次以后：私有内存 {u.own:.2f} MB，句柄 {u.handles}，GDI {u.gdi}，USER {u.user}")
    # The first ones load what they need, once.
    if len(rows) > 2:
        (n, a), (m, b) = rows[1], rows[-1]
        book.check(b.own - a.own < 1.5 and b.handles - a.handles <= 6 and b.gdi - a.gdi <= 3 and b.user - a.user <= 3,
                   f"从第 {n} 次到第 {m} 次多了：内存 {b.own - a.own:+.2f} MB，句柄 {b.handles - a.handles:+}，GDI {b.gdi - a.gdi:+}，USER {b.user - a.user:+}")
    else:
        book.check(None, "时间不够，没有做满")


@step("away", "退出以后留下什么", 20)
def away():
    if not WINE:
        code, said = run("powercfg", "/requests")
        its = "GAGA" in said.upper()
        book.check(not its if code == 0 else None, "拦着电脑睡觉的程序里" + ("没有它" if not its else "有它") if code == 0 else f"powercfg 没有回答：{said[:200]}")
    duck.quit()
    time.sleep(0.5)
    names = sorted(p.name for p in FOLDER.iterdir())
    book.check(set(names) <= {"gaga.save", "gaga.save.1", "gaga.save.2", "gaga.save.3", "measure.txt"},
               f"%APPDATA%\\GAGA 里只有存档，和刚才量占用的结果；没有 gaga.log（出过错才有）：{'、'.join(names)}")
    new = traces() - before
    its = sorted(n for n in new if "gaga" in n.lower())
    book.check(all(n.startswith("%APPDATA%\\GAGA") for n in its), f"别处没有它的东西；从打开它之前到现在，名字里有 GAGA 的只多了：{'、'.join(its)}")
    others = sorted(new - set(its))
    book.note(f"同一段时间里别的程序新添了 {len(others)} 样" + (f"：{'、'.join(others[:40])}" if others else ""))
    if not WINE:
        code, said = run("wevtutil", "qe", "Application", "/q:*[System[(EventID=1000 or EventID=1001 or EventID=1002)]]", "/f:text", "/rd:true", "/c:40")
        book.check("GAGA" not in said.upper() if code == 0 else None, "系统的事件记录里，它没有崩过、没有卡死过")


@step("scan", "更新病毒库，让自带的杀毒软件扫一遍", 30, False)
def scan():
    """Has the program and its zip file looked at. Nothing leaves the computer: that is made sure of first."""
    tool = antivirus()
    if not tool:
        return book.check(None, "没有自带的杀毒软件")
    shell("Set-MpPreference -MAPSReporting 0 -SubmitSamplesConsent 2")
    new = renew()
    fresh = until(lambda: new.poll() is not None, left() - 40, 0.1) and new.returncode == 0
    code, said = shell("$p = Get-MpPreference; $s = Get-MpComputerStatus; "
                       "\"$($p.MAPSReporting),$($p.SubmitSamplesConsent),$($s.AMRunningMode),$($s.AntivirusSignatureVersion),$($s.AntivirusSignatureLastUpdated)\"")
    if not said.startswith("0,2,"):
        return book.check(None, f"没能确认云上传和样本提交都关着，就不扫了：{said[:200]}")
    book.note(f"云上传关，样本提交关；{'病毒库刚更新过' if fresh else '病毒库没有更新成，用的是那台机器原有的'}：{said[4:]}")

    def look_at(file):
        code, said = run(tool, "-Scan", "-ScanType", "3", "-File", str(file), "-DisableRemediation", secs=max(10, left()))
        return code, " ".join(said.split())

    # Does it look at all? The file that all of them are to report, by agreement; it does nothing.
    file = duck.exe.parent.parent / "sample.txt"
    file.write_text("X5O!P%@AP[4\\PZX54(P^)7CC)7}$" + "EICAR-STANDARD-" + "ANTIVIRUS-TEST-FILE!$H+H*", encoding="ascii")
    code, said = look_at(file)
    file.unlink(missing_ok=True)
    awake = code == 2 and "EICAR" in said.upper()
    book.check(awake or None, "先拿公认的测试文件试它：报了，说明真的在扫" if awake else f"公认的测试文件它没有报，下面的结果不算数：{said[-300:]}")
    for f in (duck.exe, ZIP):
        code, said = look_at(f)
        book.check(None if code not in (0, 2) or not awake else code == 0, f"{f.name}：{'没有发现威胁' if code == 0 else said[-400:]}")


# ---------------------------------------------------------------------------------------------------- what it is for
@step("egg", "再从一颗蛋开始，这回一直点它", 35, when="play")
def egg():
    duck.quit()
    for file in FOLDER.glob("gaga.save*"):
        file.unlink()
    duck.start()
    r = duck.at()
    spot = r.x, r.b - 60
    film, took = birth([(1.5 + i * 0.7, lambda: click(*spot)) for i in range(5)])
    film.strip("egg", "从 1.5 秒起每 0.7 秒点它一下，一共五下", 24, scale=0.5)
    book.check(took < 9.5, f"点了五下的蛋，{took:.1f} 秒后它从壳里出来了（没人碰要十秒上下，点了该更快）")
    aside()
    duck.quit()
    remember(born=float(saved()["born"]) - 3600)
    duck.come()


@step("eat", "喂它一根甜玉米：拿着送到嘴边，一边打字", 25, when="play")
def eat():
    f = duck.look()
    behind(f)
    had, meter = float(saved().get("meals", 0)), Meter()
    m = open_menu()
    here = m.at.x, m.at.y
    choose("喂它", "甜玉米")
    # What it is given hangs from the pointer.
    far, near_ = f.spot(1.7, 1.5), (f.beak[0], f.beak[1] + round(0.1 * f.u))
    film = typed_on("吃东西", around(f, 2.6, 2.6, 3.3, 0.4), 8.5, [*way(0.1, 0.4, here, far), *way(0.9, 0.6, far, near_)], 0.1)
    film.strip("eat", "拿一根甜玉米送到它嘴边，1500 毫秒时送到", 24, scale=0.45)
    until(lambda: float(saved().get("meals", 0)) > had, 4, 0.1)
    # Should it count one meal twice, the second follows right after the first.
    time.sleep(1)
    ate = float(saved().get("meals", 0)) - had
    book.check(ate == 1, f"它记下吃了 {ate:.0f} 顿（该是 1 顿）")
    aside()
    g = duck.look(10)
    book.check(near(f, g, 0.3), "吃完还站在原处")
    meter.say("吃的时候")


def back(f, box, secs, every):
    """A film until it stands where it stood before, for four pictures: a menu over its nest may look like a duck for one."""
    seen = []

    def there(px, box):
        s = standing(px, box)
        seen.append(bool(s and near(f, s, 0.25)))
        return len(seen) > 3 and all(seen[-4:])

    return Film(box, secs, (), every, there)


# Its picture is wider than this, in duck units, only as long as others play with it (standing 3.5, skipping 4.7).
WIDE = 4.2


def company(f):
    """Have the chicks come? Nothing else about the duck has their colour. (How wide its picture is does not tell it: that is only a
    little wider while the rope lies on the ground.)"""
    return mask(shoot(around(f, 2.6, 2.6, 1.2, 0.3)).px(), *YELLOW).count(1) > 0.03 * f.u * f.u


def home(f, words):
    """After a game: the chicks, and the wide picture with them, are gone, and it stands where it stood before."""
    aside()
    small_ = until(lambda: duck.at().w < WIDE * f.u, 16, 0.1)
    g = duck.look(8)
    book.check(bool(small_) and near(f, g, 0.3), f"{words}，它回到原处站好" if small_ else "16 秒了，这一局还没有收场")


@step("rope", "跳绳：跟着绳子按八下", 40, when="play")
def rope():
    call()
    f, meter = duck.look(), Meter()
    open_menu()
    choose("一起玩", "跳绳")
    spot = f.spot(0, 0.6)
    move(*spot)
    # The first press sets the rope going. These are the moments at which it comes round.
    beats = [1.8 + s for s in (0, 0.8, 1.6, 2.4, 3.2, 3.949, 4.697, 5.446)]
    meanwhile([a for t in beats for a in ((t, down), (t + 0.06, up))])
    film = Film(around(f, 3.3, 3.3, 3.8, 0.8), 11.5, every=0.15)
    film.strip("rope", "跳绳：1.8 秒起按着拍子按八下，然后不按了", 24, scale=0.4)
    best = until(lambda: float(saved().get("rope", 0)), 10, 0.2) or 0
    book.check(best >= 1, f"按了八下，存档里的成绩是跳过 {best:.0f} 下（要至少 1 下）")
    book.note("八下都合拍该是 8；差一两下是按得不够准，差得多就是它没听见")
    home(f, "这一局自己收了场")
    meter.say("跳绳的时候")


@step("sass", "叫它跳绳，它先顶嘴；等不及就再点它一下", 60, when="play")
def sass():
    """How long it lets people wait for a game: never with "从不", up to three seconds when it does not feel like it, and with a
    click on it hardly at all."""
    stood = []

    def waits(words, name, impatient=False, typing=False, **lines):
        duck.quit()
        # (The third thing they ask for it never does at once.)
        remember(**{"mood": 70, "balk.balked": 0, "balk.waits": 0, "balk.told": 0, "balk.meek": 0, **{k.replace("_", "."): v for k, v in lines.items()}})
        duck.start()
        # First it says hello, with a leap.
        time.sleep(2.5)
        f = duck.look(8)
        stood.append(f)
        open_menu()
        choose("一起玩", "跳绳")
        t = now()
        move(*f.spot(0, 0.6))
        there, box = when(lambda: company(f), 9), around(f, 3.3, 3.3, 3.8, 0.8)
        film = typed_on(words, box, 5.0) if typing else Film(box, 5.0, [(0.7, down), (0.76, up)] if impatient else (), every=0.1)
        film.strip(name, words, 18, scale=0.4)
        took = (there() or t + 9) - t
        if typing:
            # What it says hangs above its tuft, or beside its head where the game wants the room above it, with a white ground of its
            # own; before it has begun to play there is nothing else. (The film begins a little after `t`.)
            skies = [Rect(*f.spot(*a), *f.spot(*b)).within(box) for a, b in (((-1.9, 3.3), (1.9, 2.35)), ((-3.3, 2.2), (-1.3, 0.8)), ((1.3, 2.2), (3.3, 0.8)))]
            most = max(mask(cut(s[2], box, sky), (228, 222, 206), (255, 255, 255)).count(1) for s in film.shots if s[1] < took - 0.4 for sky in skies)
            book.check(most > 0.2 * f.u * f.u, f"它真的开了口：头顶上或者身边有话框（{most} 个发白的像素）" if most > 0.2 * f.u * f.u else f"没有看见它说话：头顶上和身边发白的像素最多 {most} 个")
        return took

    meek = waits("「嘴硬」选了「从不」：点了就去", "sass-never", sass=0)
    first = waits("第三回叫它，它先不肯", "sass", typing=True, sass=1, balk_asked=2)
    click = waits("它不肯的时候点它一下", "sass-click", True, sass=1, balk_asked=2)
    book.check(meek < 2.5, f"「从不」：点了「跳绳」{meek:.1f} 秒后就开场")
    book.check(meek + 1.0 < first < meek + 3.6, f"第三回：它磨蹭了 {first - meek:.1f} 秒（最长三秒），然后自己去了")
    book.check(click < first - 0.5, f"等不及点它一下：{click:.1f} 秒开场，不点是 {first:.1f} 秒")
    duck.quit()
    duck.start()
    time.sleep(2.5)
    home(stood[-1], "玩到一半关掉再开")


@step("catch", "接零食：来回跑着接，再点叉收场", 50, when="play")
def snacks():
    call()
    f, meter = duck.look(), Meter()
    open_menu()
    choose("一起玩", "接零食")
    # The game is as large as it always is. Told by how the duck stands just now, the cross would be missed at times.
    unit = zoom()

    def on(dx, dy):
        return round(f.x + dx * unit), round(f.y - dy * unit)

    # To and fro under what falls, for so long that some of it is caught.
    ends, acts, t = (on(-2.9, 1.4), on(2.9, 1.4)), [], 2.0
    for i in range(11):
        acts += way(t, 1.7, ends[i % 2], ends[1 - i % 2])
        t += 1.75
    # (Over the head of the chick on the right.)
    cross = on(4.0, 2.24)
    acts += [*way(t, 0.3, ends[1], cross), (t + 0.45, down), (t + 0.52, up)]
    move(*ends[0])
    film = Film(around(f, 5.0, 5.0, 4.6, 0.8), t + 3, acts, 0.3)
    film.strip("catch", f"接零食：左右各跑几趟，{t + 0.45:.0f} 秒时点右边小鸡头顶上的叉", 24, scale=0.3)
    best = until(lambda: float(saved().get("catch", 0)), 10, 0.2) or 0
    book.check(best >= 1, f"来回接了 {t - 2:.0f} 秒，点叉收场，存档里的成绩是接到 {best:.0f} 个（要至少 1 个）")
    home(f, "收了场")
    meter.say("接零食的时候", 30)


@step("leaves", "接零食玩到一半，鼠标走开了", 40, when="more")
def leaves():
    call()
    f = duck.look()
    open_menu()
    choose("一起玩", "接零食")
    move(*f.spot(0, 1.4))
    time.sleep(4)
    if duck.at().w < WIDE * f.u:
        raise RuntimeError("四秒了，还没有开场")
    aside()
    left_ = now()
    film = Film(around(f, 5.0, 5.0, 4.6, 0.8), 22, (), 0.25, lambda px, box: duck.at().w < WIDE * f.u)
    took = now() - left_
    film.strip("leaves", "接零食玩到一半，鼠标移到远处不动：它停下来等，过一会儿自己收摊", 24, scale=0.3)
    book.check(7 < took < 16, f"鼠标移开以后，过了 {took:.0f} 秒收了场（该在十一秒上下）")
    home(f, "没人玩了")


@step("stuck", "它卡住了，再双击一次", 45, when="more")
def stuck():
    call()
    f, old = duck.look(), duck.pid
    # Only the thread that has the windows stands still, as if it were caught in a loop that never ends. (One that was just
    # waiting for something to do is not stuck, says Windows: it has to be caught at work, best while it waves.)
    thread = w.OpenThread(2 | 0x800, 0, w.GetWindowThreadProcessId(duck.hub, None))
    one, two = C.c_ulonglong(), C.c_ulonglong()

    def works():
        return w.QueryThreadCycleTime(thread, C.byref(one)) and w.QueryThreadCycleTime(thread, C.byref(two)) and two.value > one.value

    caught = False
    for i in range(12 if WINE else 5):
        call()
        until(works, 2, 0)
        w.SuspendThread(thread)
        caught = until(lambda: w.IsHungAppWindow(duck.hub), 7, 0.1)
        if caught:
            break
        w.ResumeThread(thread)
        time.sleep(0.05 * i)
    book.note(f"第 {i + 1} 次抓住它，系统{'也说它没有响应' if caught else '不觉得它卡住了'}")
    t = now()
    duck.launch()
    box = until(lambda: next((a for a in strangers() if a.pid != old and a.title), None), 25, 0.1)
    if not box:
        w.ResumeThread(thread)
        w.CloseHandle(thread)
        return book.check(False if caught else None, "它卡住以后再双击一次：25 秒里没有问要不要重新叫醒")
    took = now() - t
    time.sleep(0.5)
    shoot(box.at.grow(12)).save("stuck", "它卡住以后再双击一次，这样问")
    book.check(7 < took < 16, f"它卡住以后再双击一次：{took:.1f} 秒后问要不要重新叫醒（先等满八秒，免得冤枉一只只是忙的）")
    # The answer that is offered first is yes.
    t = now()
    key(ENTER)
    gone = until(lambda: old not in programs(duck.NAME), 10, 0.02)
    new = until(lambda: next((p for p in programs(duck.NAME) if p != old), None), 5, 0.02)
    w.CloseHandle(thread)
    if not gone or not new:
        return book.check(False, f"回答「是」以后：卡住的那只{'走了' if gone else '还在'}，新的一只{'有了' if new else '没有来'}")
    duck.adopt(new)
    there = until(lambda: duck.up() and now(), 10, 0.01)
    time.sleep(4)
    g = duck.look(8)
    book.check(bool(there) and len(programs(duck.NAME)) == 1 and not strangers(), f"按回车说「是」：{(there or t) - t:.1f} 秒后新的一只在了，还是只有一只")
    book.check(near(f, g, 0.4), f"站在原来的地方（差 {g.x - f.x:+.0f},{g.y - f.y:+.0f} 像素）")


def clipboard():
    """What lies on the clipboard: a PNG file, and a plain picture. None where there is no such thing."""
    if not until(lambda: w.OpenClipboard(None), 1):
        raise RuntimeError("剪贴板打不开")
    try:
        out = []
        for kind in (w.RegisterClipboardFormatW("PNG"), 8):
            h = w.GetClipboardData(kind)
            out.append(C.string_at(w.GlobalLock(h), w.GlobalSize(h)) if h else None)
            if h:
                w.GlobalUnlock(h)
        return out
    finally:
        w.CloseClipboard()


def unpacked(file):
    """The picture in a PNG file of the simplest kind, as ours are: its size, and red, green, blue and alpha of each pixel."""
    at, data = 8, b""
    while at < len(file):
        n, kind = struct.unpack_from(">I4s", file, at)
        part = file[at + 8 : at + 8 + n]
        if zlib.crc32(kind + part) != struct.unpack_from(">I", file, at + 8 + n)[0]:
            raise ValueError("PNG 文件的校验和不对")
        if kind == b"IHDR":
            wide, high, *how = struct.unpack(">IIBBBBB", part)
        data += part if kind == b"IDAT" else b""
        at += 12 + n
    if how != [8, 6, 0, 0, 0]:
        raise ValueError(f"PNG 不是八位带透明的：{how}")
    raw, out, last, row = zlib.decompress(data), [], bytes(wide * 4), wide * 4 + 1
    for y in range(high):
        how, r = raw[y * row], bytearray(raw[y * row + 1 : y * row + row])
        for i in range(wide * 4):
            a, b, c = r[i - 4] if i > 3 else 0, last[i], last[i - 4] if i > 3 else 0
            guess = (0, a, b, (a + b) // 2, min((a, b, c), key=lambda v: abs(a + b - c - v)))[how]
            r[i] = r[i] + guess & 255
        out.append(bytes(r))
        last = r
    return wide, high, b"".join(out)


def deed(d):
    """The same for each of them: chosen from the menu, with a hand on it, sent off by its cross, and hidden in the middle of
    it. Whatever it plays, there is nothing behind it but what was there before."""

    def do():
        call()
        # Called twice in a row it makes itself tiny first and pops up where people look.
        time.sleep(2)
        f, meter = duck.look(), Meter()
        # (Its size as it always is: just landed, it is half as high, and every place would be told wrongly.)
        f.u = zoom()
        f.spot = lambda dx, dy: (round(f.x + dx * f.u), round(f.y - dy * f.u))
        box = around(f, 3.3, 3.3, 3.8, 0.8)

        def fills(px):
            return len(px) // 4 - mask(px, [v - 4 for v in STAGE], [v + 4 for v in STAGE]).count(1)

        usual = fills(shoot(box).px())

        def begin():
            open_menu()
            choose(*([] if d.words in DEEDS else ["一起做"]), d.words)
            move(*f.spot(0, 0.6))

        begin()
        # A click on its belly now and then, as people do who wait for something to happen.
        film = Film(box, 10, [a for i in range(7) for a in ((2.2 + 1.1 * i, down), (2.28 + 1.1 * i, up))], every=0.12)
        film.strip(f"do-{d.name}", f"{d.words}：从菜单里选了它，2 秒起每秒点一下它的肚子", 30, scale=0.4)
        begins = next((s[1] for s in film.shots if changed(s[2], film.shots[0][2]) > 0.2 * usual), None)
        book.check(begins is not None and begins < 5, f"选了「{d.words}」{begins:.1f} 秒后看得见它动起来（先顶嘴的话最多三秒）" if begins else f"选了「{d.words}」，十秒里什么也没有发生")
        most = max(fills(s[2]) for s in film.shots)
        book.check(most < 0.45 * film.box.w * film.box.h and most < 4 * usual, f"四周没有垫着东西：最满的一张里不是桌面的像素有 {most / usual:.1f} 只鸭子那么多（要 4 只以内）")
        # The cross shows itself when the pointer comes near. It stands where there is more room: often that is the left side.
        def cross(side):
            move(*f.spot(side * (d.cross[0] - 0.4), d.cross[1] - 0.3))
            time.sleep(0.5)
            (x, y), r = f.spot(side * d.cross[0], d.cross[1]), round(0.1 * f.u)
            wood = mask(shoot(Rect(x - r, y - r, x + r, y + r)).px(), (249, 235, 210), (255, 247, 222))
            return wood.count(1) > 0.25 * len(wood)

        side = next((s for s in (1, -1) if cross(s)), 1)
        click(*f.spot(side * d.cross[0], d.cross[1]))
        aside()
        ends = until(lambda: (g := duck.see()) and near(f, g, 0.3) and fills(shoot(box).px()) < 1.12 * usual and now(), 6, 0.05)
        book.check(bool(ends), f"点叉，{'它收了东西，站回原处' if ends else '六秒以后还没有收完'}")
        time.sleep(1)
        begin()
        time.sleep(3.5)
        open_menu(spot=f.spot(0.15, 0.45))
        choose("隐藏")
        t = now()
        gone = until(lambda: not duck.up() and now(), 4, 0.002)
        book.check(bool(gone) and gone - t < 1, f"正做着点「隐藏」，{gone - t:.2f} 秒不见了（要一秒以内）" if gone else "正做着点「隐藏」，四秒后还在")
        call()
        aside()
        time.sleep(3)
        g = duck.look(8)
        f.x, f.y = g.x, g.y
        # (It may still have something to say to them.)
        until(lambda: fills(shoot(around(f, 3.3, 3.3, 3.8, 0.8)).px()) < 1.3 * usual, 6, 0.1)
        there = shoot(around(f, 3.3, 3.3, 3.8, 0.8))
        left_ = fills(there.px())
        if left_ >= 1.3 * usual:
            large(there, f"do-{d.name}-back", f"{d.words}：做到一半藏起来，叫回来以后")
        book.check(left_ < 1.3 * usual, f"叫回来，它空着手站着（不是桌面的像素有 {left_ / usual:.2f} 只鸭子那么多）")
        meter.say(f"「{d.words}」的时候", 30)

    return do


for d in TOGETHER:
    step(f"do_{d.name}", f"「{d.words}」：从菜单叫它，戳它，点叉收场；再叫一次，做到一半藏起来", 45, when="do")(deed(d))


@step("mouth", "「画肚皮」：拿鼠标在它肚子上画一张嘴，看那张嘴说话；它说着话再添几笔", 50, when="do")
def mouth():
    if "画肚皮" not in [d.words for d in TOGETHER]:
        return book.note("这一版还没有「画肚皮」")
    call()
    time.sleep(2)
    f, meter = duck.look(), Meter()
    f.u = zoom()
    f.spot = lambda dx, dy: (round(f.x + dx * f.u), round(f.y - dy * f.u))
    box = around(f, 3.3, 3.3, 3.8, 0.8)
    usual = len((p := shoot(box)).px()) // 4 - mask(p.px(), [v - 4 for v in STAGE], [v + 4 for v in STAGE]).count(1)
    open_menu()
    choose("一起做", "画肚皮")
    move(*f.spot(0.45, 0.35))
    # It may let them wait for three seconds; then it comes near, and by now it waits for their hand. From one corner of the mouth to the
    # other, as people draw: a hundred places in a second.
    n, t = 100, 6.5
    path = [f.spot(-0.42 + 0.84 * i / n, 0.42 + 0.20 * (2 * i / n - 1) ** 2) for i in range(n + 1)]
    acts = [*way(t - 0.6, 0.4, f.spot(0.45, 0.35), path[0]), (t, down), *((t + 0.02 + 0.012 * i, lambda q=q: move(*q)) for i, q in enumerate(path)), (t + 0.012 * n + 0.08, up)]
    # While its belly has the word they add something to that face: three short lines, some seconds apart, for its wings may lie over it
    # just then, or it draws a deep breath.
    more, was = [], path[-1]
    for t2, p, q in ((13.5, (-0.64, 0.60), (-0.46, 0.76)), (17.5, (0.46, 0.78), (0.64, 0.62)), (21.5, (-0.64, 0.30), (-0.44, 0.22))):
        line = [f.spot(p[0] + (q[0] - p[0]) * i / 24, p[1] + (q[1] - p[1]) * i / 24) for i in range(25)]
        acts += [*way(t2 - 0.6, 0.4, was, line[0]), (t2, down), *((t2 + 0.02 + 0.02 * i, lambda q=q: move(*q)) for i, q in enumerate(line)), (t2 + 0.6, up)]
        more.append((t2, line))
        was = line[-1]
    film = Film(box, 30, acts, every=0.12)
    film.strip("mouth", "画肚皮：6.5 秒起拿鼠标画一张嘴；它们俩说话的时候，13.5、17.5、21.5 秒各添一笔短的", 56, cols=8, scale=0.4)
    before = [s for s in film.shots if s[1] < t][-1]
    after = next((s for s in film.shots if s[1] > t + 0.012 * n + 0.16), film.shots[-1])
    large(Pic(film.box.w, film.box.h, after[2]), "mouth-line", "画肚皮：刚画完的那一张")
    film.sheet("mouth-first", "画肚皮：那一笔从头到尾，每一张", [s[1] for s in film.shots if t - 0.4 < s[1] < t + 0.012 * n + 0.5], zero=t, cols=6, scale=0.7)

    def dark(px, q):
        r = Rect(q[0] - 3, q[1] - 3, q[0] + 4, q[1] + 4)
        return mask(cut(px, film.box, r), (60, 30, 15), (150, 110, 90)).count(1) > 6

    on = path[4:-4:8]
    drawn, there = sum(dark(after[2], q) for q in on), sum(dark(before[2], q) for q in on)
    book.check(drawn >= 0.8 * len(on) > there + 2, f"画的线就在鼠标走过的地方（{len(on)} 处里 {drawn} 处有，画之前 {there} 处）")
    # Its belly speaks with that mouth: that opens and shuts, and nothing else changes so much down there.
    a, b = f.spot(-0.42, 0.62), f.spot(0.42, 0.18)
    low = Rect(a[0], a[1], b[0], b[1])
    talks = [s for s in film.shots if s[1] > t + 3 and changed(cut(s[2], film.box, low), cut(after[2], film.box, low)) > 0.06 * low.w * low.h]
    book.check(len(talks) > 10, f"画好以后那张嘴动了（{len(talks)} 张里和刚画完时不一样）")
    kept = []
    for t2, line in more:
        there = [sum(dark(s[2], q) for q in line[2:-2:3]) for s in film.shots if t2 - 0.7 < s[1] < t2 or t2 + 1.2 < s[1] < t2 + 1.9]
        half = len(there) // 2
        # (It leans and breathes meanwhile, and the line goes along with its skin: not in every picture is it where the mouse has been.)
        kept.append(there and sorted(there[half:])[(len(there) - half) // 2] >= 5 and max(there[:half]) <= 2)
    book.check(any(kept), f"它说着话的时候再添三笔，一秒以后还正好在鼠标划过的地方的有 {sum(map(bool, kept))} 笔（它会歪、会喘气，画跟着皮肤走，挪开了的不算：一共留下几笔看图。它捂着的时候划，是挠痒）")
    # It is over when it is as small again as it was, and says nothing any more.
    aside()
    small = lambda: len((p := shoot(box)).px()) // 4 - mask(p.px(), [v - 4 for v in STAGE], [v + 4 for v in STAGE]).count(1) < 1.12 * usual
    over = until(lambda: small() and (time.sleep(0.8) or small()), 30, 0.3)
    large(shoot(around(f, 1.4, 1.4, 2.6, 0.4)), "mouth-after", "画肚皮：演完以后，画的脸还留在肚子上")
    book.check(bool(over), "说完了，它自己收场，变回原来大小" if over else "半分多钟了还没有收场")
    meter.say("「画肚皮」的时候", 30)


@step("sign", "举个牌「去吃饭了」，复制成图片，看剪贴板里有什么", 35, when="play")
def sign():
    f = duck.look()
    box, meter = around(f, 2.0, 2.0, 3.3, 0.4), Meter()

    def wood():
        # Not every change: without its sign it soon looks elsewhere, turns round, says something.
        return mask(shoot(box).px(), *WOOD).count(1)

    bare = wood()
    behind(f)
    open_menu()
    choose("举个牌", "去吃饭了")
    film = typed_on("举着牌子", box, 5.0)
    film.strip("sign", "选了「去吃饭了」以后，同时一直在打字", 18, scale=0.55)
    # Notepad out of the way again: what has been typed would count, too. And at times it takes out something else first.
    pad.place(PLACE)
    time.sleep(1)
    n = wood()
    book.check(n - bare > 0.4 * f.u**2, f"牌子举起来了：木头颜色的点从 {bare} 个变成 {n} 个")
    # On its forehead, where that was before: the sign has the colour of its beak and hides its feet.
    open_menu(spot=f.spot(0, 1.5))
    choose("举个牌", "复制成图片")
    time.sleep(1.2)
    file, plain = clipboard()
    book.check(bool(file and plain), f"剪贴板里有 PNG 文件（{len(file or b'')} 字节）和普通图片（{len(plain or b'')} 字节）")
    if file and plain:
        wide, high, px = unpacked(file)
        book.picture("pasted", file, f"剪贴板里的 PNG，{wide} x {high}，底是透明的：微信、Word 会贴出这一张")
        corners = [px[(y * wide + x) * 4 + 3] for x in (0, wide - 1) for y in (0, high - 1)]
        solid = px[3::4].count(255)
        book.check(not any(corners) and solid > 5000 and mask(b"".join(px[i : i + 3][::-1] + b"\0" for i in range(0, len(px), 4)), *ORANGE).count(1) > 200,
                   f"里面是它和牌子：{solid} 个像素不透明，四个角的不透明度 {corners}（该都是 0）")
        size, w2, h2, planes, bits, how = struct.unpack_from("<IiiHHI", plain)
        row, flat = (w2 * 3 + 3) // 4 * 4, bytearray()
        for y in reversed(range(h2)):
            line = plain[size + y * row : size + y * row + w2 * 3]
            flat += b"".join(line[x : x + 3] + b"\xff" for x in range(0, len(line), 3))
        book.check((w2, h2, planes, bits, how) == (wide, high, 1, 24, 0), f"普通图片 {w2} x {h2}，{bits} 位，和 PNG 一样大")
        if (w2, h2) == (wide, high):
            book.picture("plain", png(w2, h2, bytes(flat)), "剪贴板里的普通图片，底是白的：画图、老程序会贴出这一张")
            off = max(abs(flat[i + 2 - k] - (255 + (px[i + k] - 255) * px[i + 3] / 255)) for i in range(0, len(px), 4) for k in range(3))
            book.check(off < 4, f"它正好是 PNG 铺在白底上的样子，差得最多的一个点差 {off:.0f}（满分 255）" + ("" if off < 4 else "：边上发黑或者底色不对"))
    m = open_menu(spot=f.spot(0, 1.5))
    if not WINE:
        inner = unfold(m, "举个牌")
        book.check(any(l.text == "去吃饭了" and l.ticked for l in lines(inner, "举个牌")), "菜单里「去吃饭了」前面有勾")
        pick(inner, "把牌子收起来", "举个牌")
    else:
        choose("举个牌", "把牌子收起来")
    aside()
    rest = [n]
    gone = until(lambda: rest.append(wood()) or rest[-1] - bare < 0.1 * f.u**2, 10, 0.3)
    book.check(bool(gone), f"叫它收了牌子，{'' if gone else '10 秒后'}木头颜色的点{'只剩' if gone else '还有'} {rest[-1]} 个")
    shoot(box).save("sign-away", "叫它收了牌子以后")
    # (With the picture for the clipboard in it: that alone is 2 MB, for a moment.)
    meter.say("举牌的时候", 28)


@step("bed", "哄它睡：看完整场上床；叫醒；再哄一次，点一下让它快点", 90, when="play")
def bed():
    call()
    f = duck.look()
    # The bed may land on either side of it.
    box, meter = around(f, 8.5, 8.5, 4.6, 1.0), Meter()

    def to_bed(least, secs, acts=()):
        """Until nothing large has stirred for six seconds: the last it does is to say good night, and to shut its eyes. At the
        beginning it stands and thinks: that is no sleep."""
        open_menu()
        choose("哄它睡")
        aside()
        seen = []

        def still(px, box):
            seen.append((now(), px))
            old = next((p for t, p in reversed(seen) if t < seen[-1][0] - 6), None)
            return old and seen[-1][0] - seen[0][0] > least + 6 and changed(px, old) < 0.04 * box.w * box.h

        film = Film(box, secs, acts, 0.3, still)
        duck.how = "睡着"
        return film, film.over(0.04)

    def wake(words):
        open_menu(spot=(duck.at().x, duck.at().y))
        # Only who sleeps can be woken: otherwise that line is not there.
        choose("叫醒它")
        aside()
        duck.how = ""
        film = back(f, box, 28, 0.3)
        g = duck.look(8)
        book.check(near(f, g, 0.4), f"{words}：" + (f"{film.shots[-4][1]:.0f} 秒后站回原处" if near(f, g, 0.4) else f"28 秒了还没有回到原处，差 {g.x - f.x:+.0f},{g.y - f.y:+.0f} 像素"))
        return film

    film, long = to_bed(10, 30)
    film.strip("to-bed", "哄它睡：从选了那一行到睡着", 30, 5, 0.2)
    # (The last six seconds without a stir are not in it, and near the end it hardly moves: so from eight.)
    book.check(8 <= long <= 22, f"不去管它，{long:.0f} 秒后躺好不动了（整场戏 17 秒上下，要在 8 到 22 秒之间）")
    wake("叫醒它").strip("wake", "叫醒它：从选了那一行到站回原处", 25, 5, 0.2)
    # On its way to where the bed will be: wherever it is then, it is in the middle of its window.
    film, short = to_bed(3, 26, [*((t, lambda: click(duck.at().x, duck.at().y)) for t in (1.6, 2.2)), (2.5, aside)])
    film.strip("to-bed-quick", "再哄它睡，1.6 秒和 2.2 秒时点它一下", 20, 5, 0.2)
    book.check(3 <= short <= 8, f"点它，{short:.0f} 秒后就躺好了（要在 3 到 8 秒之间）")
    wake("再叫醒它")
    # For these seconds there are the bed and the duck before it, and the way from one to the other.
    meter.say("上床睡觉的时候", 45)


@step("trip", "三天没理它：它收拾东西出门，再回来", 150, when="play")
def trip():
    call()
    f, meter = duck.look(), Meter()
    box = around(f, 5.6, 5.6, 4.3, 1.0)
    open_menu()
    choose("设置", "时光机", "假装三天没理它")
    aside()
    # Its nest lies there and does not stir. It only leaves while somebody is there to see it: the mouse stirs now and then.
    # Once the reeds have closed behind it, there is nothing for two seconds that anybody could take hold of.
    last, nest, whose = [], f.spot(0, 0.15), []
    here = free().l + 12, free().b - 12

    def gone(px, box):
        last.append(px)
        # (0x20: the window says that the mouse goes through it.)
        whose.append((now(), bool(about(duck.body).ex & 0x20), w.WindowFromPoint(W.POINT(*nest)) == duck.body))
        if not WINE and [lets for _, lets, _ in whose[-2:]] == [False, True]:
            # (Not in Wine: there the window behind would come up over the nest.)
            click(*nest)
            move(*here)
        return len(last) > 7 and len(set(last[-7:])) == 1

    film = Film(box, 95, [(i, lambda i=i: move(here[0] + i % 2, here[1])) for i in range(3, 94, 7)], 0.5, gone)
    duck.how = "出门"
    film.strip("leaves", "假装三天没理它：它闷闷不乐，然后出门", 36, scale=0.25)
    went = film.shots[-1][1] < 94 and not duck.see()
    book.check(went and duck.up(), f"{film.shots[-1][1] - 3:.0f} 秒后它走了，窝留在原处" if went and duck.up() else "一分半钟了，它还没有走" if duck.up() else "窗口不见了，窝也没有")
    large(shoot(around(f, 2.4, 2.4, 2.6, 0.8)), "nest", "它不在的时候")
    through = [t for t, lets, _ in whose if lets]
    heard = bool(through) and any(t >= through[0] and name == "底色" and what == "左键按下" for t, name, what, *_ in hall.heard)
    long = through[-1] - through[0] + 0.5 if through else 0
    kept, again = any(lets and mine for _, lets, mine in whose), whose[-1][2]
    book.check(went and 0.9 < long < 3.6 and not kept and again and (heard or WINE),
               f"芦苇合上后有 {long:.1f} 秒点得穿（要两秒上下）" + ("，可窝还挡着" if kept else "") + ("" if WINE else f"，那时点空窝，后面的窗口{'听见了' if heard else '没听见'}") + f"；再往后，点窝{'点得到' if again else '也点不到'}")
    m = open_menu(spot=f.spot(0, 0.15))
    words = [l.text for l in lines(m) if l.text]
    book.check(None if WINE else "喊它一声" in words, "Wine 里读不到菜单上的字" if WINE else f"右键它的窝，菜单里有：{'、'.join(words)}")
    choose("设置", "时光机", "假装它该到家了")
    aside()
    film = back(f, box, 30, 0.5)
    film.strip("home", "假装它该到家了：它走回来，带着东西", 36, scale=0.25)
    duck.how = ""
    g = duck.look(12)
    book.check(near(f, g, 0.4), f"它回来了，站在 {g.x:.0f},{g.y:.0f}（离出门的地方 {g.x - f.x:+.0f},{g.y - f.y:+.0f} 像素）")
    meter.say("出门回来这一路", 30)
    # A new start forgets what the time machine has done.
    duck.quit()
    duck.come()


# What the clock showed before somebody put it wrong, and when that was: file time, seconds of `perf_counter`.
right = None


def wall(month, day, hour, minute, second):
    """The clock of the computer shows this from now on, at the nearest turn of a year: with a date that is far off, it could not talk to
    anybody meanwhile. Says whether it does."""
    global right
    if WINE:
        return False
    if not right:
        # They would put it right behind our back.
        for service in ("w32time", "vmictimesync"):
            run("net", "stop", service)
        t = C.c_ulonglong()
        w.GetSystemTimePreciseAsFileTime(C.byref(t))
        right = t.value, time.perf_counter()
    year = time.gmtime().tm_year - (time.gmtime().tm_yday < 183) + (month < 6)
    ok = w.SetLocalTime((W.WORD * 8)(year, month, 0, day, hour, minute, second, 0)) and local()[:2] == [year, month] and local()[3:5] == [day, hour]
    book.note(f"把钟拨到 {year} 年 {month} 月 {day} 日 {hour}:{minute:02}:{second:02}" if ok else f"钟拨不动（{C.get_last_error()}）")
    return bool(ok)


def set_right():
    """The clock of the computer shows again what it would have shown."""
    global right
    if right:
        t, at = right
        s = (W.WORD * 8)()
        w.FileTimeToSystemTime(C.byref(C.c_ulonglong(t + round((time.perf_counter() - at) * 1e7))), s)
        w.SetSystemTime(s)
        right = None
        run("net", "start", "w32time")
        run("net", "start", "vmictimesync")


def seen_at(r, rgb=STAGE):
    """Where in that part of the screen something is that is not the plain ground; none if there is nothing."""
    p = shoot(r)
    m = mask(p.px(), [v - 4 for v in rgb], [v + 4 for v in rgb])
    rows = [y for y in range(p.h) if p.w - m.count(1, y * p.w, y * p.w + p.w) >= 2]
    if not rows:
        return None
    part = m[rows[0] * p.w : (rows[-1] + 1) * p.w]
    cols = [x for x in range(p.w) if part[x :: p.w].count(1) < len(part) // p.w]
    return Rect(r.l + cols[0], r.t + rows[0], r.l + cols[-1] + 1, r.t + rows[-1] + 1)


@step("edge", "放到屏幕最右边：躲出去只露半张脸；点脸叫回来；沿着边拖滚动条；刚放下就断电；一下子双击五次", 100, when="more")
def edge():
    s, f = free(), duck.look()
    y = round(s.t + s.h * 0.55)
    strip = Rect(s.r - round(3.4 * f.u), round(y - 2.6 * f.u), s.r, round(y + 0.6 * f.u)).within(s)
    hides = lambda: saved().get("edge", "0").strip() == "1"

    def put(look=False):
        """People push it against the edge of the screen and let go. Gives what is to be seen of it then: of the duck itself, up to its
        curl. What it says hangs further in, or above its head when that is short; and passes. `look`: how it gets there is looked at as well."""
        if not hides():
            bring_to_edge(s.r - 14, y)
            if look:
                flush(on(s.r - 1, y), 1, strip, "edge-slips", "它溜到屏幕右边的边后面去")
            until(hides, 8, 0.1)
        aside()
        time.sleep(4.5)
        return until(lambda: (r := seen_at(strip)) and r.w < 1.25 * f.u and r.h < 2.35 * f.u and r, 14, 0.2) or seen_at(strip)

    def bring_to_edge(x, y):
        g = duck.look()
        a = g.spot(0, 0.45)
        move(*a)
        time.sleep(0.25)
        down()
        time.sleep(0.08)
        for _, go in way(0, 0.6, a, (x, round(y - 0.7 * g.u))):
            go()
            time.sleep(0.008)
        time.sleep(0.3)
        up()

    r = put(True)
    if not r or not hides():
        shoot(screen()).save("edge", "推到屏幕右边松手以后")
        return book.check(False, f"推到屏幕右边松手：它没有躲（看得见的在 {r}）")
    large(shoot(strip), "edge", "推到屏幕右边松手：躲出去，只露半张脸")
    book.check(r.r == s.r and r.w < 1.5 * f.u, f"推到屏幕右边松手：躲出去了，只露 {r.w / f.u:.2f} 个身位宽的半张脸")

    # So long under way, and then so long until they click.
    came, hands = [], ((0.8, 0.1), (0.5, 0.05), (0.35, 0.02), (0.6, 0.5), (1.0, 1.6))
    for secs, wait in hands:
        r = put()
        if not r or not hides():
            came.append(None)
            continue
        # The middle of what is to be seen of it, about a third down: its face.
        goal, begin = ((r.l + s.r) // 2, round(r.t + r.h * 0.36)), (s.r - round(s.w * 0.35), y - round(1.5 * f.u))
        move(*begin)
        for _, go in way(0, secs, begin, goal):
            go()
            time.sleep(0.008)
        time.sleep(wait)
        click(*goal)
        came.append(bool(until(lambda: duck.see(), 4, 0.1)) and bool(until(lambda: not hides(), 4, 0.1)))
        time.sleep(2)
    missed = "、".join(f"{secs} 秒过去、停 {wait} 秒才点" for ok, (secs, wait) in zip(came, hands) if not ok)
    book.check(all(came), f"五种手速去点那半张脸，点一下就出来的有 {sum(map(bool, came))} 次" + (f"，没出来的是：{missed}" if missed else ""))
    for _ in range(3):
        # It has to be out for all that follows.
        if not hides():
            break
        aside()
        time.sleep(4.5)
        r = seen_at(strip)
        if r:
            click((r.l + s.r) // 2, round(r.t + r.h * 0.36))
            until(lambda: not hides(), 4, 0.1)
            time.sleep(2)
    shoot(strip.join(around(duck.look(8), 1.5, 1.5, 2.6, 0.3))).save("edge-back", "点了一下脸：它回到屏幕上来了")

    r = put()
    if r and hides():
        got = []
        for _ in range(3):
            since, x = now(), s.r - 6
            move(x, r.t - 90)
            time.sleep(0.4)
            down()
            for _, go in way(0, 0.8, (x, r.t - 90), (x, r.b + 60)):
                go()
                time.sleep(0.008)
            up()
            aside()
            time.sleep(3)
            mine = [what for t, name, what, *_ in hall.heard if t >= since and name == "底色"]
            got.append("左键按下" in mine and "左键松开" in mine)
        book.check((all(got) or (None if WINE else False)) and hides(), f"沿着屏幕边拖滚动条三趟，按下和松开都到了后面的窗口 {sum(got)} 趟；它{'还躲着，没有被拖出来' if hides() else '出来了'}")
    else:
        book.check(False, f"第二次推过去它没有躲（看得见的在 {r}）")

    # The power fails right after it has been carried somewhere.
    if hides():
        click((r.l + s.r) // 2, round(r.t + r.h * 0.36))
        until(lambda: duck.see(), 4, 0.1)
        time.sleep(2)
    g = bring(s.l + s.w * 0.45, s.t + s.h * 0.6)
    time.sleep(2.6)
    end(duck.pid)
    duck.ended(3)
    time.sleep(0.5)
    duck.come()
    h = duck.look(8)
    book.check(near(g, h, 0.3), f"搬到新地方三四秒就硬关掉，再打开还站在那儿（差 {h.x - g.x:+.0f},{h.y - g.y:+.0f} 像素）")
    since = now()
    for _ in range(5):
        duck.launch()
    time.sleep(6)
    book.check(len(programs(duck.NAME)) == 1 and not strangers() and not fronts(since), f"一下子双击五次：还是 {len(programs(duck.NAME))} 只，没有弹窗，没有抢走键盘")


@step("notch", "鼠标停在它身上，慢慢滚滚轮", 25, when="more")
def notch():
    f = duck.look()
    behind(f)
    m, rows = f.spot(0, 0.45), []
    for gap, turns in ((1.0, 5), (0.4, 5), (0.12, 5)):
        aside()
        ask(pad.edit, 0x115, 6)
        time.sleep(3.3)
        move(*m)
        time.sleep(0.6)
        top = ask(pad.edit, 0xCE)
        for _ in range(turns):
            hand(0x800, data=-120 & 0xFFFFFFFF)
            time.sleep(gap)
        time.sleep(0.4)
        rows.append(ask(pad.edit, 0xCE) - top)
    aside()
    book.check(all(n >= 9 for n in rows) or (None if WINE else False), f"每格隔 1 秒、0.4 秒、0.12 秒各滚五格，后面的记事本分别滚了 {rows[0]}、{rows[1]}、{rows[2]} 行（一格三行，最多丢头两格）")
    book.check(pokes(duck.look()), "滚完再捏它，它照样有反应")


@step("taps", "鼠标停在翅膀上不动，连点十二下；脚上也来一遍", 40, when="more")
def taps():
    """After the first click its wing beats, and its foot is up in the air: neither is under the pointer any more. Still every
    click is meant for it, and none for the window that is behind it."""
    name, rows = "垫在它底下的窗口", []
    h = hall.window(name, (196, 214, 232), around(duck.look(), 2.6, 2.6, 2.8, 0.6))
    # The one people work in. (Only that way Windows lays it over what is there already.)
    front(h)
    try:
        if WINE:
            # It draws a new window over all that are there, and be they on top for ever.
            duck.quit()
            duck.come()

        def heard(since):
            return sum(t >= since and who == name and what == "左键按下" for t, who, what, *_ in hall.heard)

        def twelve(part, gap):
            f = duck.look(8)
            move(*(f.feet[1] if part == "foot" else f.spot(*GRIPS[part][1])))
            time.sleep(0.5)
            since, felt = now(), 0
            for _ in range(12):
                down()
                felt += bool(until(duck.holds, 0.08, 0.01))
                time.sleep(0.05)
                up()
                time.sleep(gap - 0.05)
            aside()
            return felt, heard(since)

        for part, gap in (("wing", 0.25), ("wing", 0.4), ("foot", 0.25), ("foot", 0.4)):
            felt, through = twelve(part, gap)
            time.sleep(1.5)
            if not felt:
                # Not one: the pointer was beside it. After so many pokes it stands there puffed up, and has its foot elsewhere.
                time.sleep(4)
                felt, through = twelve(part, gap)
                time.sleep(1.5)
            rows.append((part, gap, felt, through))
        f = duck.look(8)
        large(shoot(around(f, 2.4, 2.4, 2.7, 0.4)), "taps", "它底下垫着一扇浅蓝的窗，刚连点完")
        # Does it hear at all? (Only now: in Wine a click brings that window up over the duck. After so many clicks the duck may have
        # gone a little: so near that side of the window which is further from it.)
        since, g = now(), rect_of(h)
        click(g.l + 12 if f.x - g.l > g.r - f.x else g.r - 12, f.spot(0, 1.0)[1])
        beside = until(lambda: heard(since), 2)
    finally:
        hall.close(h)
    words = "；".join(f"{'翅膀' if part == 'wing' else '脚'}上每隔 {gap} 秒点一下，它接住 {felt} 下，漏到后面 {through} 下" for part, gap, felt, through in rows)
    book.check(bool(beside) and all(felt == 12 and not through for *_, felt, through in rows),
               f"停在一处连点十二下：{words}（点在它旁边，后面那扇窗{'听得见' if beside else '也没听见，漏没漏说不准'}）")


@step("hours", "能做的每一样轮着来，几个小时不停：看它会不会越玩越大", 600, when="hours")
def hours():
    """What a program forgets to give back is little each time, and shows only after the hundredth. So: everything it can do, one after the
    other, with a hand on it, again and again as long as there is time. Once it is hidden in the middle of it, once called to the middle of
    the screen, and once it may play to its end."""
    r, rows = random.Random(7), []
    things = [*((*([] if d.words in DEEDS else ["一起做"]), d.words) for d in TOGETHER), ("一起玩", "跳绳"), ("一起玩", "接零食"),
              ("喂它", "甜玉米"), ("举个牌", "去吃饭了"), ("哄它睡",), ("设置", "时光机", "假装三天没理它")]
    pid, began = duck.pid, now()

    def hand(f, secs, calm=0.4):
        """Presses, pulls and rubs on it and around it, and for a while nothing."""
        ends = now() + secs
        while now() < ends:
            x, y = f.spot(r.uniform(-1.2, 1.2), r.uniform(0.05, 2.0))
            move(x, y)
            time.sleep(0.12)
            down()
            for _ in range(r.choice((1, 1, 6, 20))):
                move(x := x + r.randint(-9, 9), y := y + r.randint(-9, 9))
                time.sleep(0.02)
            time.sleep(r.choice((0.05, 0.2, 0.6)))
            up()
            time.sleep(calm + r.uniform(0, 1.4))

    def one(path, ends):
        def stands():
            nonlocal f
            f = duck.look(20)
            f.u = zoom()
            f.spot = lambda dx, dy: (round(f.x + dx * f.u), round(f.y - dy * f.u))
            return f.spot(0.15, 0.45)

        def nest():
            """What it has left behind lies about, and between the things people reach the window below: the spot nearest to where it stood
            that has nothing but its things around it."""
            r, mine = duck.at(), lambda x, y: w.WindowFromPoint(W.POINT(x, y)) == duck.body
            spots = [(x, y) for y in range(r.t + 10, r.b - 10, 5) for x in range(r.l + 10, r.r - 10, 5)
                     if all(mine(x + a, y + b) for a, b in ((0, 0), (-8, 0), (8, 0), (0, -8), (0, 8)))]
            return min(spots, key=lambda q: abs(q[0] - f.x) + abs(q[1] - f.y + 0.5 * f.u), default=f.spot(0, 0.15))

        f = None
        open_menu(spot=stands)
        choose(*path)
        if path[-1] == "哄它睡":
            aside()
            time.sleep(20)
            duck.how = "睡着"
            hand(f, 6)
            aside()
            time.sleep(1)
            open_menu(spot=(duck.at().x, duck.at().y))
            choose("叫醒它")
            duck.how = ""
        elif path[0] == "设置":
            # It only leaves while somebody is there to see it: the mouse stirs now and then, to and fro, for input while the pointer
            # stays where it is would be somebody typing, and them it does not leave. (Wine takes many a move for that: there it may
            # take minutes.) What stays is its nest, and that does not stir.
            seen, ends = [], now() + (240 if WINE else 120)
            try:
                while len(seen) < 12 or len(set(seen[-12:])) > 1:
                    if now() > ends:
                        raise RuntimeError(f"{'四' if WINE else '两'}分钟了还没走，窗口 {duck.at()}")
                    time.sleep(0.5)
                    seen.append(shoot(duck.at().grow(4)).px())
                    if len(seen) > 80 and len(seen) % 40 == 0:
                        move(free().l + 12 + len(seen) // 40 % 2, free().b - 12)
                duck.how = "出门"
                open_menu(spot=nest)
                choose("设置", "时光机", "假装它该到家了")
                duck.how = ""
                aside()
                until(duck.see, 60, 0.5)
            finally:
                # Three days later it may be New Year's Eve. So whatever has happened, the clock is set right again, and wherever it is,
                # it comes back from there at once.
                g = duck.see()
                open_menu(spot=g.spot(0.15, 0.45) if g else nest)
                choose("设置", "时光机", "回到现在")
                duck.how = ""
                aside()
                until(duck.see, 60, 0.5)
        elif path[0] == "举个牌":
            aside()
            time.sleep(6)
            open_menu(spot=f.spot(0, 1.5))
            choose("举个牌", "把牌子收起来")
        else:
            hand(f, 15)
            if ends == 0:
                # (Whoever stands there with nothing in its wings may have been carried off by now.)
                open_menu(spot=(duck.see() or f).spot(0.15, 0.45))
                choose("隐藏")
                time.sleep(1.5)
        aside()
        if ends == 2:
            until(duck.see, 90, 0.5)

    n, played = 0, 0
    # (As long as there is time for one more round like those before.)
    while not n or left() > 1.3 * (now() - began) / n + 60:
        n += 1
        for i, path in enumerate(things):
            # (The way out and home again takes two minutes: every third time is enough.)
            if path[0] == "设置" and n % 3 != 1:
                continue
            if not duck.alive() or duck.pid != pid:
                shoot(screen()).save("gone", f"第 {n} 遍，「{path[-1]}」之前")
                return book.check(False, f"玩了 {(now() - began) / 60:.0f} 分钟，它没了（第 {n} 遍，「{path[-1]}」之前）")
            t = now()
            try:
                one(path, (n + i) % 3)
                played += 1
            except RuntimeError as e:
                book.note(f"第 {n} 遍「{path[-1]}」：{e}")
                close_menu()
                duck.how = ""
            # Whatever it was at, called it stands there again. (Not in the same moment: nobody has two hands for that.)
            time.sleep(0.8)
            call()
            if n == 1:
                print(f"           「{path[-1]}」{now() - t:.0f} 秒")
        # Alone for a quarter of a minute: so each time it is counted in the same state.
        call()
        aside()
        until(duck.see, 30, 0.5)
        time.sleep(6)
        a = duck.used()
        time.sleep(10)
        b = duck.used()
        rows.append(SimpleNamespace(round=n, minute=(now() - began) / 60, own=b.own, most=b.most, handles=b.handles, gdi=b.gdi, user=b.user, core=share(a, b)[0]))
        print(f"           第 {n} 遍，{rows[-1].minute:.0f} 分钟：内存 {b.own:.1f} MB（最多时 {b.most:.1f}），句柄 {b.handles}，画图对象 {b.gdi}，窗口对象 {b.user}")
        if n == 1 or n % 8 == 0:
            large(shoot(duck.at().grow(30)), "hours", f"第 {n} 遍以后，{rows[-1].minute:.0f} 分钟")
        book.steps[-1]["rows"] = [vars(x) for x in rows]
        book.write()
    long = (now() - began) / 60
    book.check(duck.alive() and duck.pid == pid and not strangers(), f"连着玩了 {long:.0f} 分钟、{n} 遍、{played} 样，它一直在，没有弹过窗")
    # The first times it still gets to know what it will need. After that nothing may grow.
    third = max(1, len(rows) // 3)
    early, late = rows[third : 2 * third] or rows[:1], rows[-third:]
    mid = lambda some, what: statistics.median(getattr(x, what) for x in some)
    many = None if len(rows) < 6 else True
    a, b = mid(early, "own"), mid(late, "own")
    book.check(many and (b - a < 2.0 and (WINE or b < 30)), f"内存没有越玩越大：中间那段 {a:.1f} MB，最后那段 {b:.1f} MB（最多再涨 2 MB，30 MB 以内）；最多的时候 {rows[-1].most:.1f} MB")
    for what, words in (("handles", "句柄"), ("gdi", "画图对象"), ("user", "窗口对象")):
        a, b = mid(early, what), mid(late, what)
        book.check(many and b - a <= 3, f"{words}没有越玩越多：中间那段 {a:.0f} 个，最后那段 {b:.0f} 个")
    if rows[-1].core is not None:
        book.note(f"站着不动时占用：头一遍以后 {rows[0].core:.2f}%，最后 {rows[-1].core:.2f}%（合一个核）")


@step("midnight", "把钟拨到十二月三十一日，看零点那一幕", 45, when=None)
def midnight():
    turn()


@step("board", "再拨一次，这回它举着「新年好」守到零点", 70, when=None)
def board():
    """As on the evening itself: it has said yes, and holds the board up. That has to go down for the calendar, and comes up again."""
    turn(board=True)


def turn(board=False):
    """Only by its name, and after everything else has been handed in: while the clock of the whole computer is wrong, it may
    lose touch with whoever has lent it to us."""
    call()
    f = duck.look()
    # The calendar may stand on either side of it, and paper flies high.
    box = around(f, 3.6, 3.6, 4.4, 0.6)
    duck.quit()
    was, torn = (FOLDER / "gaga.save").read_text("utf-8"), saved().get("torn")
    # Should it end here, everything else is on the page.
    book.write()
    true = time.time() - time.perf_counter()
    clock, turns = wall(12, 31, 23, 59, 30 if board else 42), None
    try:
        # It has been well, was here a minute ago, and is not in bed at this hour.
        then = time.time()
        remember(last=then - 60, born=then - 40 * 86400, mood=80, bed=60, wake=450)
        if board:
            # (First it says hello, with a leap: a click where it stood just before would go past it.)
            duck.come()
            open_menu()
            choose("举个牌", "新年好")
            aside()
        else:
            duck.start()
        if not clock:
            time.sleep(4)
            # (Its face: the board hides the rest of it.)
            open_menu(spot=f.spot(0, 1.5) if board else duck.look(8).spot(0.15, 0.45))
            choose("设置", "时光机", "假装要跨年了")
            aside()
            turns = now() + 10.5
        strikes("board" if board else "midnight", f, box, torn, board, turns)
    finally:
        duck.quit()
        set_right()
        (FOLDER / "gaga.save").write_text(was, "utf-8")
        if clock:
            clock_is_right(true)


def clock_is_right(true):
    off = time.time() - true - time.perf_counter()
    book.check(abs(off) < 2, f"钟拨回来了：{time.strftime('%Y-%m-%d %H:%M', time.gmtime())} UTC，差 {off:+.1f} 秒")


def midnight():
    """When the day turns or has turned, by the clock on the wall. (To turn that takes a busy computer some seconds: what has been counted
    since then is wrong by as much.)"""
    hour, minute, second, thousandths = local()[4:]
    return now() - ((hour * 60 + minute) * 60 + second + thousandths / 1000) + (86400 if hour > 11 else 0)


def strikes(name, f, box, torn, board, turns=None):
    """The year turns, now by the clock on the wall, now (`turns`) by its time machine: what is there to be seen of that, in a film of this
    name?"""
    clock = turns is None
    turns = midnight() if clock else turns
    # (Its first words in the new year may be a question. Then it waits seven seconds for an answer before it holds up the board.)
    secs = turns - now() + (19 if board else 9)
    # (To and fro: input while the pointer stays where it is, twice in two seconds, is somebody typing, and it does not
    # disturb them. It would wait until they have finished.)
    awake = [(i, lambda i=i: move(free().l + 12 + i // 2 % 2, free().b - 12)) for i in range(1, int(secs) if board else 26, 2)]
    film = Film(box, secs, awake, 0.15)
    zero = turns - film.began
    film.strip(name, "跨年：0 毫秒是零点", 36, scale=0.35, zero=zero, since=max(0, zero - 4))
    # The last picture of the old year, with the calendar beside it: how much is different before that, how much after?
    # (From its forehead down: above that its last words may just be fading.)
    brow = 4 * film.box.w * max(0, f.spot(0, 2.5)[1] - film.box.t)
    all_of_it = [(s[1] - zero, s[2][brow:]) for s in film.shots]
    old = [px for t, px in all_of_it if -3 < t < -0.1]
    after = saved().get("torn")
    if clock:
        book.check(after != torn, "零点一过，日历的最后一页撕下来了，存档里也记着" if after != torn else "过了零点，那一页没有撕")
    else:
        book.check(None, "这里的钟拨不了，用时光机的「假装要跨年了」看了同一幕：真的走过零点没测成")
    if not old:
        # That computer was so busy that the film only began in the new year.
        book.check(None, f"这台电脑正忙，零点后 {all_of_it[0][0]:.1f} 秒才拍到第一张：零点前后没得比，只能看图")
        return
    usual = sorted(changed(px, old[-1]) for px in old)[len(old) // 2]
    much = [(t, changed(px, old[-1])) for t, px in all_of_it if t > 0.3]
    n = max(m for _, m in much)
    # (With its board it turns to the calendar before midnight, and the board goes along: that is much by itself. When it puts that away and
    # sets out, it is more all the same.)
    lively = max(3000, (2 if board else 3) * usual)
    begins = next((t for t, m in much if m > lively), None)
    book.check(n > lively, f"零点以后画面热闹起来：最多有 {n} 个像素和零点前不一样（零点前三秒里平常是 {usual} 个）")
    # (In Wine every move of the mouse may count as typing: it waits until that has stopped.)
    soon = begins is not None and begins < 4
    book.check(soon if soon or not WINE else None, f"零点后 {begins:.1f} 秒它就动身去撕（要 4 秒以内：人在，手又没在打字）" if begins else "零点以后它没有动身")
    if board:
        # (The time machine puts away what it holds before it shows this. So there only the end of it can be seen.)
        wood = [(s[1] - zero, mask(s[2], *WOOD).count(1)) for s in film.shots]
        held, late = (statistics.median([n for t, n in some]) for some in ([x for x in wood if -3 < x[0] < -0.1], wood[-8:]))
        least, down_at = min((n, t) for t, n in wood if 0 < t < 9)
        large = least + 0.4 * f.u**2
        if clock:
            book.check(held > large, f"它放下牌子去撕：木头颜色的点从 {held:.0f} 个少到 {least} 个")
        again = next((t for t, n in wood if t > down_at and n > large), None)
        book.check(again is not None and late > large, f"撕完它自己把「新年好」举起来：零点后 {again:.1f} 秒，木头颜色的点从 {least} 个变成 {late:.0f} 个" if again else f"撕完以后牌子没有举起来（木头颜色的点只有 {late:.0f} 个）")


@step("evening", "跨年的一整晚，作息没人改过：举着「新年好」过十点半，过零点，再去睡", 330, when=None)
def evening():
    """As it is for people who have changed nothing: its bedtime comes before midnight. With its board for the new year it stays up all the
    same, sees that in, and is in bed soon after."""
    call()
    f = duck.look()
    box = around(f, 3.6, 3.6, 4.4, 0.6)
    duck.quit()
    was, torn, true = (FOLDER / "gaga.save").read_text("utf-8"), saved().get("torn"), time.time() - time.perf_counter()
    book.write()

    def there(secs, every=0.5):
        """They are there, and do not type: now and then the mouse stirs (see `strikes`)."""
        return Film(box, secs, [(i, lambda i=i: move(free().l + 12 + i // 2 % 2, free().b - 12)) for i in range(1, int(secs), 2)], every)

    try:
        if not wall(12, 31, 22, 28, 50):
            return book.check(None, "这里的钟拨不了：一整晚没测成")
        then = time.time()
        remember(last=then - 60, born=then - 40 * 86400, mood=80, bed=1350, wake=450)
        duck.come()
        open_menu()
        choose("举个牌", "新年好")
        aside()
        there(max(1, (22 * 60 + 30 - local()[4] * 60 - local()[5]) * 60 - local()[6] - 4), 2)
        there(54).strip("evening-late", "十点半前四秒起，每两秒一张：它没有去睡", 28, cols=7, scale=0.3)
        m = open_menu(spot=f.spot(0, 1.5))
        up = any(l.text == "新年好" and l.ticked for l in lines(unfold(m, "举个牌"), "举个牌"))
        close_menu()
        aside()
        book.check(up, f"{local()[4]}:{local()[5]:02}，过了它平时上床的十点半：{'它还举着「新年好」站着' if up else '牌子没有了'}")
        wall(12, 31, 23, 59, 30)
        strikes("evening-midnight", f, box, torn, True)
        # From here on nobody touches anything.
        wall(1, 1, 0, 19, 56)
        aside()
        # (Its bed may stand on either side of it.)
        film = Film(around(f, 4.8, 4.8, 3.4, 0.6), 100, every=0.5)
        film.strip("evening-bed", "零点二十前四秒起：它收了牌子去睡", 30, cols=6, scale=0.27, since=58)
        m = open_menu(spot=(duck.at().x, duck.at().y))
        sleeps = any(l.text.startswith("叫醒它") for l in lines(m))
        close_menu()
        book.check(sleeps, f"{local()[4]}:{local()[5]:02}，{'它自己上床睡了' if sleeps else '它还没有去睡'}（零点二十以后，没人动鼠标，它打三个哈欠就去）")
    finally:
        duck.quit()
        set_right()
        (FOLDER / "gaga.save").write_text(was, "utf-8")
        clock_is_right(true)


# ---------------------------------------------------------------------------------------------------- one after the other
ZIP = HERE / "site" / "GAGA-windows.zip"


def ground():
    """One plain colour under everything, as large as the screen is now; and the same on every other screen."""
    global stage
    for i, s in enumerate(m.free for m in monitors()):
        h = wings[i - 1] if 0 < i <= len(wings) else None if i else stage
        if not h:
            h = hall.window("底色", STAGE, s, 0x8000000, behind=1)
            if i:
                wings.append(h)
            else:
                stage = h
        elif rect_of(h) != s:
            w.SetWindowPos(h, 1, s.l, s.t, s.w, s.h, 0x10)
    while len(wings) >= len(monitors()):
        hall.close(wings.pop())


def ready():
    """Before a step: the duck stands there on a blue ground, Notepad is in front, nothing else is about."""
    if not duck.alive():
        book.note("它不在，重新打开")
        duck.start()
    ground()
    if pad:
        if rect_of(pad.h) != PLACE:
            pad.place(PLACE)
        if w.GetForegroundWindow() != pad.h:
            front(pad.h)
    if not until(duck.up, 3, 0.05):
        book.note("它没有出来，喊它一声")
        call()
    aside()
    if saved().get("edge", "0").strip() != "0" and not until(duck.see, 2, 0.2):
        # It hides behind the edge of the screen. A new start would find it there again: it remembers that.
        call()
    # Whatever the last step has left it in, a bed or a game: a new start forgets that.
    if not until(duck.see, 4, 0.2):
        book.note("它没有好好站着，重新打开")
        duck.quit()
        duck.come()


def tidy():
    """After a step, however it ended: no button held, no menu open."""
    for vk, b in ((1, LEFT), (2, RIGHT)):
        if C.windll.user32.GetAsyncKeyState(vk) & 0x8000:
            up(b)
    close_menu()
    if some := strangers():
        book.check(False, f"它冒出没料到的窗：{'、'.join(f'{a.kind}「{a.title}」' for a in some)}")
        dismiss(some)
    aside()


def attempt(name, *jobs):
    """Does one after the other. One that fails says why, and the next one goes on."""
    for do in jobs:
        try:
            do()
        except Exception as e:
            book.check(None, f"做到一半停下了：{e}", trace=traceback.format_exc())
            large(shoot(desk()), f"{name}-stopped", "停下时的屏幕", 1 if desk() == screen() else 0.5)


def finish():
    """Writes the page and ends everything. Always well: it is the page that tells what is wrong, not an exit code."""
    set_right()
    book.write()
    sys.stdout.flush()
    for pid in [*programs(duck.NAME), *([pad.pid] if pad else [])]:
        end(pid)
    os._exit(0)


def guard():
    """Whatever may hang: the page is written in time."""
    time.sleep(max(1, LIMIT + 15 - now()))
    book.note("时间到了，后面的没有做")
    finish()


def main():
    global book, hall, duck, LIMIT, ZIP, OLDER
    sys.stdout.reconfigure(encoding="utf-8", errors="replace", line_buffering=True)
    a = argparse.ArgumentParser()
    a.add_argument("out", nargs="?", default="real")
    a.add_argument("--zip", type=Path, default=ZIP)
    a.add_argument("--older", type=Path, default=OLDER, help="the zip file of the version before, for the step newer")
    a.add_argument("--seconds", type=float, default=LIMIT)
    a.add_argument("--only", default="", help="names of steps; play: its sleep, the egg, food, games, the sign, the bed, the trip; more: the edge of the screen, the wheel; do: what they do together; hours: all of it, as long as --seconds says; midnight")
    a = a.parse_args()
    if not WINE and not os.environ.get("GITHUB_ACTIONS"):
        sys.exit("这会接管整个桌面、改时区、重启任务栏、关掉浏览器，只在 GitHub 的一次性电脑上或 Wine 里跑")
    ZIP, OLDER, LIMIT = a.zip, a.older, a.seconds
    only = set(filter(None, a.only.split(",")))
    chosen = [s for s in STEPS if s.name in only | {"machine", "start"} or s.when in (only or {"usual"})]
    w.SetProcessDpiAwarenessContext(-4)
    # The display must not go dark: the duck would not show itself.
    w.SetThreadExecutionState(0x80000003)
    book, hall = Book(Path(a.out).resolve()), Hall()
    # Not into the folder for things that pass away: from there GAGA would refuse to start with the computer.
    home = Path(os.environ["USERPROFILE"]) / "GAGA-test"
    shutil.rmtree(home, ignore_errors=True)
    zipfile.ZipFile(ZIP).extractall(home)
    duck = Duck(next(home.rglob("GAGA.exe")))
    threading.Thread(target=guard, daemon=True).start()
    if WINE:
        threading.Thread(target=fidget, daemon=True).start()
    begun = False
    for s in chosen:
        book.begin(s.name, s.title)
        did, could = toil()
        if left() < s.least:
            book.check(None, "时间不够，没有做")
            continue
        attempt(s.name, *([ready] if begun and s.needs else []), s.do, tidy)
        begun = begun or s.name == "start"
        book.steps[-1]["secs"] = round(now() - book.steps[-1]["began"], 1)
        # Where others took all of it, whatever came late is no fault of the duck.
        more, every = toil()
        book.steps[-1]["busy"] = 100 * (more - did) / max(1, every - could)
        book.write()
    finish()


if __name__ == "__main__":
    main()
