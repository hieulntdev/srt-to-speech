"""Own the worker and its native children for the lifetime of the desktop host pipe."""

import ctypes
from ctypes import wintypes
import msvcrt
import threading
import time


class _BasicLimits(ctypes.Structure):
    _fields_ = [
        ("process_time", ctypes.c_int64), ("job_time", ctypes.c_int64),
        ("flags", wintypes.DWORD), ("min_working_set", ctypes.c_size_t),
        ("max_working_set", ctypes.c_size_t), ("active_processes", wintypes.DWORD),
        ("affinity", ctypes.c_size_t), ("priority", wintypes.DWORD),
        ("scheduling", wintypes.DWORD),
    ]


class _ExtendedLimits(ctypes.Structure):
    _fields_ = [
        ("basic", _BasicLimits), ("io_counters", ctypes.c_uint64 * 6),
        ("memory_limits", ctypes.c_size_t * 4),
    ]


def watch_parent() -> None:
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    handle = wintypes.HANDLE
    kernel.CreateJobObjectW.argtypes = [ctypes.c_void_p, wintypes.LPCWSTR]
    kernel.CreateJobObjectW.restype = handle
    kernel.SetInformationJobObject.argtypes = [handle, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD]
    kernel.GetCurrentProcess.restype = handle
    kernel.AssignProcessToJobObject.argtypes = [handle, handle]
    kernel.CloseHandle.argtypes = [handle]

    job = kernel.CreateJobObjectW(None, None)
    if not job:
        raise ctypes.WinError(ctypes.get_last_error())
    limits = _ExtendedLimits()
    limits.basic.flags = 0x2000  # JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
    if not kernel.SetInformationJobObject(job, 9, ctypes.byref(limits), ctypes.sizeof(limits)):
        raise ctypes.WinError(ctypes.get_last_error())
    if not kernel.AssignProcessToJobObject(job, kernel.GetCurrentProcess()):
        raise ctypes.WinError(ctypes.get_last_error())

    # The handle is non-inheritable. Windows also closes it on normal worker exit.
    # A blocking CRT read holds the stdin lock during DLL initialization.
    # Peek without reading so native imports can inspect their standard handles.
    kernel.PeekNamedPipe.argtypes = [handle, ctypes.c_void_p, wintypes.DWORD,
                                     ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p]
    pipe = msvcrt.get_osfhandle(0)

    def wait_for_disconnect() -> None:
        while kernel.PeekNamedPipe(pipe, None, 0, None, None, None):
            time.sleep(0.05)
        kernel.CloseHandle(job)

    threading.Thread(target=wait_for_disconnect, daemon=True).start()
