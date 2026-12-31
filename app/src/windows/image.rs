use crate::ui::Picture;
use windows::core::Interface;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};

pub fn factory() -> windows::core::Result<IWICImagingFactory> { unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) } }

pub fn opened(wic: &IWICImagingFactory, bytes: &[u8]) -> windows::core::Result<IWICBitmapDecoder> {
    unsafe {
        let stream = wic.CreateStream()?;
        stream.InitializeFromMemory(bytes)?;
        wic.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)
    }
}

pub fn pixels(wic: &IWICImagingFactory, source: &IWICBitmapSource, most: u32) -> windows::core::Result<Picture> {
    unsafe {
        let (mut w, mut h) = (0, 0);
        source.GetSize(&mut w, &mut h)?;
        let mut source = source.clone();
        if w > most {
            let (nw, nh) = (most, ((h as u64 * most as u64) / w as u64).max(1) as u32);
            let scaler = wic.CreateBitmapScaler()?;
            scaler.Initialize(&source, nw, nh, WICBitmapInterpolationModeFant)?;
            source = scaler.cast()?;
            (w, h) = (nw, nh);
        }
        let plain = wic.CreateFormatConverter()?;
        plain.Initialize(&source, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        if w as u64 * h as u64 > 60_000_000 { return Err(windows::Win32::Foundation::E_OUTOFMEMORY.into()); }
        let mut all = vec![0u8; (w * h * 4) as usize];
        plain.CopyPixels(std::ptr::null(), w * 4, &mut all)?;
        Ok(Picture { pixels: all, w, h })
    }
}

pub fn decode(bytes: &[u8]) -> Option<Picture> { let wic = factory().ok()?; let frame = unsafe { opened(&wic, bytes).ok()?.GetFrame(0).ok()? }; pixels(&wic, &frame.cast().ok()?, 1600).ok() }
