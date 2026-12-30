"""Exercise the local GPU probe without loading a driver."""

from contextlib import redirect_stdout
import ctypes
import io
import json
from pathlib import Path
import sys
import unittest
from unittest.mock import Mock, patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import probe_gpu


def write_result(kind, value):
    def write(output, *_):
        ctypes.cast(output, ctypes.POINTER(kind))[0] = value
        return 0
    return write


def write_error_name(code, output):
    names = {2: b"CUDA_ERROR_OUT_OF_MEMORY", 100: b"CUDA_ERROR_NO_DEVICE", 999: b"CUDA_ERROR_UNKNOWN"}
    return write_result(ctypes.c_char_p, names[code])(output)


class ProbeGpu(unittest.TestCase):
    def setUp(self):
        self.library = Mock(spec=[*probe_gpu.SIGNATURES, "cuGetErrorName"])
        for name in probe_gpu.SIGNATURES:
            getattr(self.library, name).return_value = 0
        self.loader = self.enterContext(patch.object(probe_gpu.ctypes, "CDLL", return_value=self.library))
        self.library.cuDriverGetVersion.side_effect = write_result(ctypes.c_int, 12000)
        self.library.cuDeviceGetCount.side_effect = write_result(ctypes.c_int, 2)
        self.library.cuDeviceGet.side_effect = write_result(ctypes.c_int, 7)
        self.library.cuDeviceGetName.side_effect = self.device_name
        self.library.cuDeviceTotalMem_v2.side_effect = write_result(ctypes.c_size_t, 4_294_967_296)
        self.library.cuCtxCreate_v2.side_effect = write_result(ctypes.c_void_p, 1)
        self.library.cuMemAlloc_v2.side_effect = write_result(ctypes.c_uint64, 0x100000001)
        self.library.cuMemcpyHtoD_v2.side_effect = self.copy_to_device
        self.library.cuMemcpyDtoH_v2.side_effect = self.copy_from_device
        self.library.cuGetErrorName.side_effect = write_error_name

    def device_name(self, output, _, device):
        self.assertEqual(device.value, 7)
        output.value = b"Test GPU"
        return 0

    def copy_to_device(self, address, source, size):
        self.assertEqual(address.value, 0x100000001)
        self.assertEqual(size, 32)
        self.device_bytes = ctypes.string_at(source, size)
        return 0

    def copy_from_device(self, destination, address, size):
        self.assertEqual(address.value, 0x100000001)
        ctypes.memmove(destination, self.device_bytes, size)
        return 0

    def test_exact_roundtrip_on_selected_device(self):
        stdout = io.StringIO()
        with redirect_stdout(stdout):
            self.assertEqual(probe_gpu.main(["--device", "1"]), 0)
        self.assertEqual(json.loads(stdout.getvalue()), {
            "schema_version": 1,
            "api": "cuda_driver",
            "device_ordinal": 1,
            "driver_api_version": 12000,
            "device_count": 2,
            "device": {"name": "Test GPU", "total_memory_bytes": 4_294_967_296},
            "roundtrip": {"size_bytes": 32, "exact_match": True},
            "status": "passed",
        })
        self.assertEqual(self.library.cuDeviceGet.call_args.args[1], 1)
        self.assertEqual(self.device_bytes, bytes(range(32)))
        names = [name for name, *_ in self.library.mock_calls]
        self.assertEqual(names, [
            "cuInit", "cuDriverGetVersion", "cuDeviceGetCount", "cuDeviceGet", "cuDeviceGetName",
            "cuDeviceTotalMem_v2", "cuCtxCreate_v2", "cuMemAlloc_v2", "cuMemcpyHtoD_v2", "cuMemcpyDtoH_v2",
            "cuMemFree_v2", "cuCtxDestroy_v2",
        ])

    def test_missing_library_reports_failure_without_loader_details(self):
        self.loader.side_effect = OSError("private loader path")
        stdout = io.StringIO()
        with redirect_stdout(stdout):
            self.assertEqual(probe_gpu.main([]), 1)
        report = json.loads(stdout.getvalue())
        self.assertEqual(report["errors"], [{
            "stage": "load_driver", "reason": "driver_library_unavailable", "library": "libcuda.so.1",
        }])
        self.assertNotIn("private loader path", stdout.getvalue())

    def test_cuda_initialization_failure_stops_before_device_access(self):
        self.library.cuInit.return_value = 100
        report = probe_gpu.probe(0)
        self.assertEqual(report["status"], "failed")
        self.assertEqual(report["errors"], [{
            "stage": "cuInit", "reason": "cuda_error", "cuda_result": 100,
            "cuda_error_name": "CUDA_ERROR_NO_DEVICE",
        }])
        self.library.cuDeviceGet.assert_not_called()

    def test_invisible_device_stops_before_context_creation(self):
        report = probe_gpu.probe(2)
        self.assertEqual(report["device_count"], 2)
        self.assertEqual(report["errors"], [{
            "stage": "select_device", "reason": "device_ordinal_not_visible",
        }])
        self.library.cuCtxCreate_v2.assert_not_called()

    def test_allocation_failure_destroys_context(self):
        self.library.cuMemAlloc_v2.side_effect = None
        self.library.cuMemAlloc_v2.return_value = 2
        report = probe_gpu.probe(0)
        self.assertEqual(report["errors"][0]["stage"], "cuMemAlloc_v2")
        self.library.cuMemFree_v2.assert_not_called()
        self.library.cuCtxDestroy_v2.assert_called_once()

    def test_byte_mismatch_is_retained_with_cleanup_failure(self):
        self.library.cuMemcpyDtoH_v2.side_effect = None  # The host buffer stays zeroed.
        self.library.cuMemFree_v2.return_value = 999
        report = probe_gpu.probe(0)
        self.assertEqual(report["status"], "failed")
        self.assertEqual(report["roundtrip"], {"size_bytes": 32, "exact_match": False})
        self.assertEqual([error["stage"] for error in report["errors"]], ["verify_roundtrip", "cuMemFree_v2"])
        self.library.cuCtxDestroy_v2.assert_called_once()


if __name__ == "__main__":
    unittest.main()
