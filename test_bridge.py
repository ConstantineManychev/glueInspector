import ctypes
import os
import sys

class InspStats(ctypes.Structure):
    _fields_ = [
        ("is_valid", ctypes.c_bool),
        ("avg_thick", ctypes.c_float),
        ("max_dev", ctypes.c_float),
        ("has_gaps", ctypes.c_bool),
        ("has_dots", ctypes.c_bool),
    ]

class InspConfig(ctypes.Structure):
    _fields_ = [
        ("mode", ctypes.c_int32),
        ("base_px_to_mm", ctypes.c_float),
        ("cone_width_mm", ctypes.c_float),
    ]

def get_lib_path():
    ext = ".dll" if sys.platform == "win32" else ".dylib" if sys.platform == "darwin" else ".so"
    
    base_dir = os.path.dirname(os.path.abspath(__file__))
    
    lib_path = os.path.join(base_dir, "glue_inspector_core", "target", "release", f"libglue_inspector_core{ext}")
    
    if not os.path.exists(lib_path):
        raise FileNotFoundError(f"No lib by path: {lib_path}\nBe shour that you make 'cargo build --release'")
        
    return lib_path

def run_test():
    core = ctypes.CDLL(get_lib_path())

    core.scan_frame.argtypes = (
        ctypes.c_uint32, 
        ctypes.c_uint32, 
        ctypes.POINTER(ctypes.c_uint8), 
        InspConfig
    )
    core.scan_frame.restype = InspStats

    w = 1920
    h = 1080
    
    cfg = InspConfig(mode=1, base_px_to_mm=0.0, cone_width_mm=50.0)
    
    img_buffer = (ctypes.c_uint8 * (w * h * 3))()

    res = core.scan_frame(w, h, img_buffer, cfg)

    print("=== Core Validation Results ===")
    print(f"Valid Cone: {res.is_valid}")
    print(f"Thickness:  {res.avg_thick:.2f} mm")
    print(f"Deviation:  {res.max_dev:.2f} mm")
    print(f"Has Gaps:   {res.has_gaps}")
    print(f"Has Dots:   {res.has_dots}")

if __name__ == "__main__":
    run_test()