use crate::ui::Picture;
use objc2::rc::autoreleasepool;
use objc2::runtime::ProtocolObject;
use objc2::AnyThread;
use objc2_app_kit::{NSImage, NSPasteboard, NSPasteboardTypePNG, NSPasteboardTypeString, NSPasteboardTypeTIFF};
use objc2_foundation::{NSArray, NSData, NSFileManager, NSSearchPathDirectory, NSSearchPathDomainMask, NSString, NSURL};
use std::path::{Path, PathBuf};

fn address(place: &Path) -> objc2::rc::Retained<NSURL> { NSURL::fileURLWithPath(&NSString::from_str(&place.to_string_lossy())) }

pub fn pictures() -> Option<PathBuf> {
    autoreleasepool(|_| {
        let found = NSFileManager::defaultManager().URLsForDirectory_inDomains(NSSearchPathDirectory::PicturesDirectory, NSSearchPathDomainMask::UserDomainMask);
        found.firstObject().and_then(|u| u.path()).map(|p| PathBuf::from(p.to_string()))
    }).or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join("Pictures")))
}

pub fn trash(place: &Path) -> bool { autoreleasepool(|_| NSFileManager::defaultManager().trashItemAtURL_resultingItemURL_error(&address(place), None).is_ok()) }

pub fn pasted(most: usize) -> String {
    let text = autoreleasepool(|_| NSPasteboard::generalPasteboard().stringForType(unsafe { NSPasteboardTypeString }).map(|t| t.to_string())).unwrap_or_default();
    let units: Vec<u16> = text.encode_utf16().take(most).collect();
    String::from_utf16_lossy(&units).replace("\r\n", " ").replace(['\r', '\n', '\t'], " ")
}

pub fn copy_picture(_picture: &Picture, png: Vec<u8>) -> bool {
    autoreleasepool(|_| {
        let board = NSPasteboard::generalPasteboard();
        let png = NSData::with_bytes(&png);
        let tiff = NSImage::initWithData(NSImage::alloc(), &png).and_then(|i| i.TIFFRepresentation());
        board.clearContents();
        let done = board.setData_forType(Some(&png), unsafe { NSPasteboardTypePNG });
        if tiff.is_some() { board.setData_forType(tiff.as_deref(), unsafe { NSPasteboardTypeTIFF }); }
        done
    })
}

pub fn copy_file(file: &Path) -> bool {
    autoreleasepool(|_| {
        let board = NSPasteboard::generalPasteboard();
        board.clearContents();
        board.writeObjects(&NSArray::from_retained_slice(&[ProtocolObject::from_retained(address(file))]))
    })
}
