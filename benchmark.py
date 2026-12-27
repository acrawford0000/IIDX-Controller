"""Measure PawDeck resident memory and CPU on Windows or Linux. No pip dependencies."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
from contextlib import contextmanager


@contextmanager
def sampler(pid):
    """Return a reader for RSS bytes, peak RSS bytes and cumulative CPU seconds."""
    if sys.platform.startswith("linux"):
        proc = Path("/proc") / str(pid)
        ticks = os.sysconf("SC_CLK_TCK")

        def read():
            # The process name may contain spaces and parentheses.
            fields = (proc / "stat").read_text().rsplit(")", 1)[1].split()
            status = (proc / "status").read_text().splitlines()
            kb = {line.split(":")[0]: int(line.split()[1]) for line in status
                  if line.startswith(("VmRSS:", "VmHWM:"))}
            return kb["VmRSS"] * 1024, kb["VmHWM"] * 1024, (int(fields[11]) + int(fields[12])) / ticks

        yield read
    elif sys.platform == "win32":
        import ctypes as c
        from ctypes import wintypes as w

        class Memory(c.Structure):
            _fields_ = [("size", w.DWORD), ("faults", w.DWORD),
                        ("peak", c.c_size_t), ("rss", c.c_size_t),
                        ("remaining", c.c_size_t * 6)]

        kernel = c.WinDLL("kernel32", use_last_error=True)
        kernel.OpenProcess.restype = w.HANDLE
        handle = w.HANDLE(kernel.OpenProcess(0x0410, False, pid))
        if not handle:
            raise c.WinError(c.get_last_error())
        counters = Memory(c.sizeof(Memory))
        times = [c.c_uint64() for _ in range(4)]

        def read():
            if not kernel.K32GetProcessMemoryInfo(handle, c.byref(counters), counters.size):
                raise c.WinError(c.get_last_error())
            if not kernel.GetProcessTimes(handle, *(c.byref(t) for t in times)):
                raise c.WinError(c.get_last_error())
            return counters.rss, counters.peak, (times[2].value + times[3].value) / 10_000_000

        try:
            yield read
        finally:
            kernel.CloseHandle(handle)
    else:
        raise SystemExit("Supported platforms are Windows and Linux.")


@contextmanager
def target(binary, pid):
    if pid:
        yield pid
        return
    with tempfile.TemporaryDirectory(prefix="pawdeck-bench-") as temp:
        env = dict(os.environ, PAWDECK_CONFIG=str(Path(temp) / "settings.json"))
        options = {}
        if os.name == "nt":
            startup = subprocess.STARTUPINFO()
            startup.dwFlags |= subprocess.STARTF_USESHOWWINDOW
            startup.wShowWindow = 4  # SW_SHOWNOACTIVATE
            options["startupinfo"] = startup
        proc = subprocess.Popen([str(Path(binary).resolve(strict=True))], env=env,
                                stdout=subprocess.DEVNULL, **options)
        try:
            yield proc.pid
            if proc.poll() is not None:
                raise SystemExit("Overlay closed before the benchmark finished.")
        finally:
            if proc.poll() is None:
                proc.terminate()
                try:
                    proc.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    proc.wait()


def measure(binary, args):
    with target(binary, args.pid) as pid, sampler(pid) as read:
        time.sleep(args.warmup)
        rss, peak, cpu = read()
        samples = [rss]
        start = time.monotonic()
        end = start + args.seconds
        while (remaining := end - time.monotonic()) > 0:
            time.sleep(min(remaining, 0.25))
            rss, peak, current = read()
            samples.append(rss)
        elapsed = time.monotonic() - start
        return dict(target=binary or f"pid={pid}", seconds=round(elapsed, 2),
                    mean_mib=round(sum(samples) / len(samples) / 2**20, 2),
                    peak_mib=round(peak / 2**20, 2),
                    delta_mib=round((samples[-1] - samples[0]) / 2**20, 2),
                    cpu_percent=round(100 * (current - cpu) / elapsed, 2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binaries", nargs="*", help="PawDeck executables to run sequentially in demo mode")
    parser.add_argument("--pid", type=int, help="Observe an existing process without stopping it")
    parser.add_argument("--seconds", type=float, default=15)
    parser.add_argument("--warmup", type=float, default=3)
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    if args.seconds < 0.25 or args.warmup < 0:
        parser.error("Use at least 0.25 seconds and a nonnegative warmup.")
    if args.pid is not None and (args.binaries or args.pid <= 0):
        parser.error("Supply a positive PID without executable paths.")
    exe = "pawdeck.exe" if os.name == "nt" else "pawdeck"
    default = next((str(p) for p in (Path(exe), Path("target/release") / exe) if p.is_file()), exe)
    results = []
    for path in args.binaries or [None if args.pid else default]:
        try:
            row = measure(path, args)
        except (KeyError, OSError) as error:
            raise SystemExit(f"Cannot sample {path or args.pid}: {error}") from error
        results.append(row)
        if not args.json:
            print("{target} | RSS {mean_mib:.1f} MiB avg, {peak_mib:.1f} peak, {delta_mib:+.1f} change"
                  " | CPU {cpu_percent:.1f}% of one core | {seconds:.1f}s".format(**row), flush=True)
    if args.json:
        print(json.dumps(results))


if __name__ == "__main__":
    main()
