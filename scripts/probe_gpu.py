#!/usr/bin/env python3
"""Probe local NVIDIA CUDA device access on 64-bit Linux."""

import argparse
from contextlib import ExitStack
import ctypes
from ctypes import POINTER, byref, c_char_p, c_int, c_size_t, c_uint, c_uint64, c_void_p
import json
import sys


LIBRARY = "libcuda.so.1"
PAYLOAD = bytes(range(32))
SIGNATURES = {
    "cuInit": (c_uint,),
    "cuDriverGetVersion": (POINTER(c_int),),
    "cuDeviceGetCount": (POINTER(c_int),),
    "cuDeviceGet": (POINTER(c_int), c_int),
    "cuDeviceGetName": (c_void_p, c_int, c_int),
    "cuDeviceTotalMem_v2": (POINTER(c_size_t), c_int),
    "cuCtxCreate_v2": (POINTER(c_void_p), c_uint, c_int),
    "cuCtxDestroy_v2": (c_void_p,),
    "cuMemAlloc_v2": (POINTER(c_uint64), c_size_t),
    "cuMemFree_v2": (c_uint64,),
    "cuMemcpyHtoD_v2": (c_uint64, c_void_p, c_size_t),
    "cuMemcpyDtoH_v2": (c_void_p, c_uint64, c_size_t),
}


class ProbeError(Exception):
    def __init__(self, stage, reason, **details):
        super().__init__(f"{stage}: {reason}")
        self.details = {"stage": stage, "reason": reason, **details}


class Driver:
    def __init__(self):
        try:
            self.library = ctypes.CDLL(LIBRARY)
        except OSError:
            raise ProbeError("load_driver", "driver_library_unavailable", library=LIBRARY) from None

    def call(self, name, *args):
        function = getattr(self.library, name, None)
        if function is None:
            raise ProbeError(name, "driver_symbol_unavailable")
        function.argtypes = SIGNATURES[name]
        function.restype = c_int
        code = function(*args)
        if code:
            raise ProbeError(name, "cuda_error", cuda_result=code, cuda_error_name=self.error_name(code))

    def error_name(self, code):
        function = getattr(self.library, "cuGetErrorName", None)
        if function is None:
            return None
        function.argtypes = (c_int, POINTER(c_char_p))
        function.restype = c_int
        name = c_char_p()
        if function(code, byref(name)) == 0 and name.value:
            return name.value.decode("ascii", errors="replace")
        return None

    def cleanup(self, errors, name, resource):
        try:
            self.call(name, resource)
        except ProbeError as error:
            errors.append(error.details)


def probe(ordinal):
    report = {"schema_version": 1, "api": "cuda_driver", "device_ordinal": ordinal}
    errors = []
    try:
        if sys.platform != "linux" or ctypes.sizeof(c_void_p) != 8:
            raise ProbeError("platform", "requires_64_bit_linux")
        driver = Driver()
        driver.call("cuInit", 0)
        version, count, device = c_int(), c_int(), c_int()
        driver.call("cuDriverGetVersion", byref(version))
        report["driver_api_version"] = version.value
        driver.call("cuDeviceGetCount", byref(count))
        report["device_count"] = count.value
        if not 0 <= ordinal < count.value:
            raise ProbeError("select_device", "device_ordinal_not_visible")
        driver.call("cuDeviceGet", byref(device), ordinal)
        name, total_memory = ctypes.create_string_buffer(256), c_size_t()
        driver.call("cuDeviceGetName", name, len(name), device)
        driver.call("cuDeviceTotalMem_v2", byref(total_memory), device)
        report["device"] = {"name": name.value.decode("utf-8", errors="replace"),
                            "total_memory_bytes": total_memory.value}

        with ExitStack() as stack:
            context, address = c_void_p(), c_uint64()
            driver.call("cuCtxCreate_v2", byref(context), 0, device)
            stack.callback(driver.cleanup, errors, "cuCtxDestroy_v2", context)
            size = len(PAYLOAD)
            driver.call("cuMemAlloc_v2", byref(address), size)
            stack.callback(driver.cleanup, errors, "cuMemFree_v2", address)
            sent = ctypes.create_string_buffer(PAYLOAD, size)
            received = ctypes.create_string_buffer(size)
            driver.call("cuMemcpyHtoD_v2", address, sent, size)
            driver.call("cuMemcpyDtoH_v2", received, address, size)
            exact = received.raw == PAYLOAD
            report["roundtrip"] = {"size_bytes": size, "exact_match": exact}
            if not exact:
                raise ProbeError("verify_roundtrip", "returned_bytes_differ")
    except ProbeError as error:
        errors.insert(0, error.details)

    report["status"] = "failed" if errors else "passed"
    if errors:
        report["errors"] = errors
    return report


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--device", type=int, default=0, help="CUDA-visible device ordinal (default: 0)")
    args = parser.parse_args(argv)
    if args.device < 0:
        parser.error("--device must be non-negative")

    report = probe(args.device)
    print(json.dumps(report, indent=2, sort_keys=True))
    return int(report["status"] != "passed")


if __name__ == "__main__":
    sys.exit(main())
