"""Platform and accelerator detection for the VieNeu-TTS v3 Turbo backend.

VieNeu-TTS v3 Turbo ships two engines: a torch-free ONNX Runtime engine that runs
on CPU, and a PyTorch engine used for GPU."""

from __future__ import annotations

from dataclasses import dataclass
import os
import platform
import sys
from typing import Any

BACKEND_ENV = "SRT_TO_SPEECH_TTS_BACKEND"
DEVICE_ENV = "SRT_TO_SPEECH_TTS_DEVICE"
PRECISION_ENV = "SRT_TO_SPEECH_TTS_PRECISION"
THREADS_ENV = "SRT_TO_SPEECH_TTS_THREADS"

AUTO = "auto"
ONNX_BACKEND = "onnx"
PYTORCH_BACKEND = "pytorch"
CPU_DEVICE = "cpu"
CUDA_DEVICE = "cuda"

# ONNX graph variants published in the model repository: int8 (smaller/faster,
# upstream default) and fp32 (maximum quality, slower).
DEFAULT_PRECISION = "int8"
PRECISIONS = ("int8", "fp32")


@dataclass(frozen=True)
class RuntimePlan:
    """Resolved engine configuration handed to ``Vieneu(mode="v3turbo", ...)``."""

    backend: str
    device: str
    precision: str | None
    threads: int
    reason: str


def _text(value: object) -> str:
    return str(value).strip().lower() if value is not None else ""


def _torch() -> Any | None:
    """Return the imported ``torch`` module, or ``None`` when it is not installed."""
    try:
        import torch
    except Exception:
        return None
    return torch


def torch_version() -> str | None:
    torch = _torch()
    return getattr(torch, "__version__", None) if torch is not None else None


def cuda_available() -> bool:
    torch = _torch()
    if torch is None:
        return False
    try:
        return bool(torch.cuda.is_available())
    except Exception:
        return False


def onnxruntime_version() -> str | None:
    try:
        import onnxruntime
    except Exception:
        return None
    return getattr(onnxruntime, "__version__", None)


def machine_architecture() -> str:
    return platform.machine() or "unknown"


def _threads(value: object) -> int:
    try:
        resolved = int(str(value).strip())
    except (TypeError, ValueError):
        return 0
    return resolved if resolved > 0 else 0


def _accelerated_device(requested: str) -> str | None:
    if requested == CUDA_DEVICE:
        return CUDA_DEVICE if cuda_available() else None
    return None


def _cpu_plan(threads: int, reason: str, precision: str) -> RuntimePlan:
    return RuntimePlan(ONNX_BACKEND, CPU_DEVICE, precision, threads, reason)


def resolve_runtime(
    backend: str | None = None,
    device: str | None = None,
    precision: str | None = None,
    threads: int | None = None,
) -> RuntimePlan:
    """Resolve the engine backend/device, honouring env overrides when present.

    Auto uses CUDA when available and otherwise selects ONNX on CPU.
    """
    backend = _text(backend) or _text(os.environ.get(BACKEND_ENV)) or AUTO
    device = _text(device) or _text(os.environ.get(DEVICE_ENV)) or AUTO
    precision = _text(precision) or _text(os.environ.get(PRECISION_ENV)) or DEFAULT_PRECISION
    resolved_threads = _threads(threads if threads is not None else os.environ.get(THREADS_ENV, ""))
    if precision not in PRECISIONS:
        precision = DEFAULT_PRECISION
    if device == "gpu":
        device = CUDA_DEVICE

    if backend == ONNX_BACKEND:
        return _cpu_plan(resolved_threads, "backend=onnx requested (the ONNX path is CPU-only)", precision)

    if backend == PYTORCH_BACKEND:
        accelerated = _accelerated_device(device)
        if accelerated is None:
            requested = device if device != AUTO else "an accelerator"
            return _cpu_plan(
                resolved_threads,
                f"backend=pytorch requested but {requested} is unavailable",
                precision,
            )
        return RuntimePlan(PYTORCH_BACKEND, accelerated, None, resolved_threads, f"backend=pytorch on {accelerated}")

    if backend != AUTO:
        return _cpu_plan(resolved_threads, f"unknown backend {backend!r}", precision)

    if device == CPU_DEVICE:
        return _cpu_plan(resolved_threads, "device=cpu requested", precision)

    if device == CUDA_DEVICE:
        accelerated = _accelerated_device(device)
        if accelerated is None:
            return _cpu_plan(resolved_threads, f"device={device} requested but unavailable", precision)
        return RuntimePlan(PYTORCH_BACKEND, accelerated, None, resolved_threads, f"device={device} requested")

    if cuda_available():
        return RuntimePlan(AUTO, AUTO, precision, resolved_threads, "CUDA accelerator available")
    return _cpu_plan(resolved_threads, "no GPU accelerator available", precision)


def cpu_fallback(reason: str, precision: str | None = None) -> RuntimePlan:
    """The plan to retry with when an accelerated backend could not initialise."""
    return RuntimePlan(
        ONNX_BACKEND,
        CPU_DEVICE,
        precision if precision in PRECISIONS else DEFAULT_PRECISION,
        0,
        reason,
    )


def environment_lines() -> list[str]:
    """Short hardware/software summary for the terminal log and diagnostics."""
    lines = [
        f"Platform: {platform.system()} {platform.release()} ({machine_architecture()})",
        f"Python: {platform.python_version()} at {sys.executable}",
    ]
    torch = torch_version()
    lines.append(f"PyTorch: {torch if torch else 'not installed (not required for the ONNX path)'}")
    lines.append(f"CUDA available: {cuda_available()}")
    onnx = onnxruntime_version()
    if onnx:
        lines.append(f"ONNX Runtime: {onnx}")
    return lines


def plan_lines(plan: RuntimePlan) -> list[str]:
    precision = plan.precision or "n/a (PyTorch path)"
    threads = plan.threads or "engine default"
    return [
        f"TTS backend: {plan.backend}",
        f"TTS device: {plan.device}",
        f"TTS precision: {precision}",
        f"TTS threads: {threads}",
        f"TTS selection: {plan.reason}",
    ]


def log_environment(stream: Any = None) -> None:
    """Print the hardware/software summary as plain log lines."""
    output = stream if stream is not None else sys.stdout
    for line in environment_lines():
        print(line, file=output, flush=True)


def log_plan(plan: RuntimePlan, stream: Any = None) -> None:
    """Print the resolved engine plan as plain log lines."""
    output = stream if stream is not None else sys.stdout
    for line in plan_lines(plan):
        print(line, file=output, flush=True)


def _main(argv: list[str] | None = None) -> int:
    """Hardware diagnostic: `python -m srt_to_speech.tts.hardware`."""
    print("srt-to-speech — hardware diagnostic\n")
    log_environment()
    for line in plan_lines(resolve_runtime()):
        print(line)
    return 0


if __name__ == "__main__":
    raise SystemExit(_main())
