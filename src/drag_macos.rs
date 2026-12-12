use crate::model::{ActivePane, FileEntry};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

static ACTIVE_INTERNAL_DRAG: Mutex<Option<(ActivePane, Vec<FileEntry>)>> = Mutex::new(None);
static NEEDS_REFRESH_AFTER_DRAG: AtomicBool = AtomicBool::new(false);

pub fn take_active_internal_drag() -> Option<(ActivePane, Vec<FileEntry>)> {
    ACTIVE_INTERNAL_DRAG.lock().ok().and_then(|mut g| g.take())
}

pub fn clear_active_internal_drag() {
    if let Ok(mut g) = ACTIVE_INTERNAL_DRAG.lock() {
        *g = None;
    }
}

pub fn take_needs_refresh_after_drag() -> bool {
    NEEDS_REFRESH_AFTER_DRAG.swap(false, Ordering::SeqCst)
}

#[cfg(target_os = "macos")]
#[allow(unexpected_cfgs)]
mod mac {
    use super::*;
    use objc::declare::ClassDecl;
    use objc::rc::autoreleasepool;
    use objc::runtime::{Class, Object, Protocol, Sel};
    use objc::{class, msg_send, sel, sel_impl};
    use std::ffi::CString;
    use std::ptr;
    use std::sync::OnceLock;

    #[repr(C)]
    #[derive(Copy, Clone)]
    struct NSPoint {
        x: f64,
        y: f64,
    }

    unsafe impl objc::Encode for NSPoint {
        fn encode() -> objc::Encoding {
            unsafe { objc::Encoding::from_str("{CGPoint=dd}") }
        }
    }

    #[repr(C)]
    #[derive(Copy, Clone)]
    struct NSSize {
        width: f64,
        height: f64,
    }

    unsafe impl objc::Encode for NSSize {
        fn encode() -> objc::Encoding {
            unsafe { objc::Encoding::from_str("{CGSize=dd}") }
        }
    }

    #[repr(C)]
    #[derive(Copy, Clone)]
    struct NSRect {
        origin: NSPoint,
        size: NSSize,
    }

    unsafe impl objc::Encode for NSRect {
        fn encode() -> objc::Encoding {
            unsafe { objc::Encoding::from_str("{CGRect={CGPoint=dd}{CGSize=dd}}") }
        }
    }

    // NSDragOperationCopy (1) | NSDragOperationLink (2) | NSDragOperationGeneric (4) | NSDragOperationMove (16)
    const DRAG_OPERATIONS_ALL: usize = 1 | 2 | 4 | 16;

    extern "C" fn dragging_source_operation_mask(
        _this: &Object,
        _sel: Sel,
        _session: *mut Object,
        _context: usize,
    ) -> usize {
        DRAG_OPERATIONS_ALL
    }

    extern "C" fn dragging_session_ended(
        _this: &Object,
        _sel: Sel,
        _session: *mut Object,
        _screen_point: NSPoint,
        operation: usize,
    ) {
        clear_active_internal_drag();
        if operation != 0 {
            NEEDS_REFRESH_AFTER_DRAG.store(true, Ordering::SeqCst);
        }
    }

    fn get_dragging_source() -> *mut Object {
        static SOURCE_PTR: OnceLock<usize> = OnceLock::new();
        let addr = *SOURCE_PTR.get_or_init(|| unsafe {
            let superclass = class!(NSObject);
            let cls = if let Some(existing) = Class::get("RusterDraggingSource") {
                existing
            } else {
                let mut decl = ClassDecl::new("RusterDraggingSource", superclass)
                    .expect("Failed to declare RusterDraggingSource");
                if let Some(proto) = Protocol::get("NSDraggingSource") {
                    decl.add_protocol(proto);
                }
                decl.add_method(
                    sel!(draggingSession:sourceOperationMaskForDraggingContext:),
                    dragging_source_operation_mask
                        as extern "C" fn(&Object, Sel, *mut Object, usize) -> usize,
                );
                decl.add_method(
                    sel!(draggingSession:endedAtPoint:operation:),
                    dragging_session_ended
                        as extern "C" fn(&Object, Sel, *mut Object, NSPoint, usize),
                );
                decl.register()
            };
            let instance: *mut Object = msg_send![cls, new];
            instance as usize
        });
        addr as *mut Object
    }

    pub fn start_file_drag(
        paths: &[PathBuf],
        source_pane: ActivePane,
        entries: Vec<FileEntry>,
    ) -> bool {
        if paths.is_empty() {
            return false;
        }

        if let Ok(mut g) = ACTIVE_INTERNAL_DRAG.lock() {
            *g = Some((source_pane, entries));
        }

        let started = autoreleasepool(|| unsafe {
            let nsapp: *mut Object = msg_send![class!(NSApplication), sharedApplication];
            if nsapp.is_null() {
                return false;
            }
            let event: *mut Object = msg_send![nsapp, currentEvent];
            if event.is_null() {
                return false;
            }
            let window: *mut Object = msg_send![event, window];
            if window.is_null() {
                return false;
            }
            let content_view: *mut Object = msg_send![window, contentView];
            if content_view.is_null() {
                return false;
            }

            let location_in_window: NSPoint = msg_send![event, locationInWindow];
            let nil_view: *mut Object = ptr::null_mut();
            let view_point: NSPoint =
                msg_send![content_view, convertPoint: location_in_window fromView: nil_view];

            let items_array: *mut Object = msg_send![class!(NSMutableArray), arrayWithCapacity: paths.len()];
            if items_array.is_null() {
                return false;
            }

            let workspace: *mut Object = msg_send![class!(NSWorkspace), sharedWorkspace];

            for (idx, path) in paths.iter().enumerate() {
                let path_str = path.to_string_lossy();
                let Ok(c_path) = CString::new(path_str.as_ref()) else {
                    continue;
                };
                let ns_path: *mut Object =
                    msg_send![class!(NSString), stringWithUTF8String: c_path.as_ptr()];
                if ns_path.is_null() {
                    continue;
                }
                let ns_url: *mut Object = msg_send![class!(NSURL), fileURLWithPath: ns_path];
                if ns_url.is_null() {
                    continue;
                }

                let drag_item: *mut Object = msg_send![class!(NSDraggingItem), alloc];
                let drag_item: *mut Object =
                    msg_send![drag_item, initWithPasteboardWriter: ns_url];
                if drag_item.is_null() {
                    continue;
                }

                let icon: *mut Object = if !workspace.is_null() {
                    msg_send![workspace, iconForFile: ns_path]
                } else {
                    ptr::null_mut()
                };

                let icon_size = NSSize {
                    width: 32.0,
                    height: 32.0,
                };
                if !icon.is_null() {
                    let _: () = msg_send![icon, setSize: icon_size];
                }

                let offset = (idx.min(5) as f64) * 3.0;
                let frame = NSRect {
                    origin: NSPoint {
                        x: view_point.x - 16.0 + offset,
                        y: view_point.y - 16.0 - offset,
                    },
                    size: icon_size,
                };
                let _: () = msg_send![drag_item, setDraggingFrame: frame contents: icon];
                let _: () = msg_send![items_array, addObject: drag_item];
                let _: () = msg_send![drag_item, release];
            }

            let count: usize = msg_send![items_array, count];
            if count == 0 {
                return false;
            }

            let source = get_dragging_source();
            let session: *mut Object = msg_send![
                content_view,
                beginDraggingSessionWithItems: items_array
                event: event
                source: source
            ];
            !session.is_null()
        });

        if !started {
            clear_active_internal_drag();
        }
        started
    }
}

#[cfg(not(target_os = "macos"))]
mod mac {
    use super::*;

    pub fn start_file_drag(
        _paths: &[PathBuf],
        _source_pane: ActivePane,
        _entries: Vec<FileEntry>,
    ) -> bool {
        false
    }
}

pub use mac::start_file_drag;
