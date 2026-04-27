use std::slice;

#[repr(C)]
pub struct InspStats
{
    pub is_valid: bool,
    pub avg_thick: f32,
    pub max_dev: f32,
    pub has_gaps: bool,
    pub has_dots: bool,
}

#[repr(C)]
pub enum CaptureMode
{
    FactoryMotion,
    ManualStaticTable,
}

#[repr(C)]
pub struct InspConfig
{
    pub mode: CaptureMode,
    pub base_px_to_mm: f32,
    pub cone_width_mm: f32,
}

#[no_mangle]
pub extern "C" fn scan_frame(w: u32, h: u32, buf_ptr: *const u8, cfg: InspConfig) -> InspStats
{
    let size = (w * h * 3) as usize;
    let raw_img = unsafe
    {
        slice::from_raw_parts(buf_ptr, size)
    };

    let px_to_mm = resolve_scale(raw_img, w, h, &cfg);
    let glue_mask = extract_mask(raw_img, w, h);
    
    eval_mask(&glue_mask, w, h, px_to_mm)
}

fn resolve_scale(img: &[u8], w: u32, h: u32, cfg: &InspConfig) -> f32
{
    match cfg.mode
    {
        CaptureMode::FactoryMotion => cfg.base_px_to_mm,
        CaptureMode::ManualStaticTable => calc_dyn_scale(img, w, h, cfg.cone_width_mm),
    }
}

fn calc_dyn_scale(img: &[u8], w: u32, h: u32, real_w: f32) -> f32
{
    let px_w = find_cone_bounds(img, w, h);
    
    if px_w > 0.0
    {
        real_w / px_w
    }
    else
    {
        0.0
    }
}

fn find_cone_bounds(_img: &[u8], _w: u32, _h: u32) -> f32
{
    1500.0 
}

fn extract_mask(_img: &[u8], _w: u32, _h: u32) -> Vec<u8>
{
    Vec::new()
}

fn eval_mask(mask: &[u8], _w: u32, _h: u32, _scale: f32) -> InspStats
{
    if mask.is_empty()
    {
        return InspStats
        {
            is_valid: false,
            avg_thick: 0.0,
            max_dev: 0.0,
            has_gaps: true,
            has_dots: false,
        };
    }

    InspStats
    {
        is_valid: true,
        avg_thick: 1.0,
        max_dev: 0.15,
        has_gaps: false,
        has_dots: false,
    }
}