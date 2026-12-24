//! Runs without a harness so that it owns the main thread, which is the one
//! thread AppKit lets a window be made on and the one `listen` needs.
#![cfg_attr(target_os = "macos", allow(unsafe_code))]

/// The listing protocol nextest speaks to a harness of its own: one test, never ignored.
fn listed_instead_of_run() -> bool {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--list") {
        if !args.iter().any(|a| a == "--ignored") {
            println!("main_thread: test");
        }
        return true;
    }
    false
}

#[cfg(not(target_os = "macos"))]
fn main() {
    let _ = listed_instead_of_run();
}

#[cfg(target_os = "macos")]
fn main() {
    if listed_instead_of_run() {
        return;
    }
    use std::cell::RefCell;
    use std::ptr::NonNull;
    use std::rc::Rc;

    use linkunbound_mac::{
        Event, color_behind_the_page, cursor, dress_window, is_in_front, keep_off_the_taskbar,
        let_whoever_opens_next_come_forward, liquid_glass, listen, reduces_transparency,
        take_off_glass, tuck_beside, wear_glass, work_area_at,
    };
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2::{MainThreadOnly, msg_send};
    use objc2_app_kit::{
        NSAccessibility, NSAppearanceCustomization, NSApplication, NSApplicationActivationPolicy,
        NSBackingStoreType, NSColor, NSFloatingWindowLevel, NSGlassEffectView, NSView,
        NSVisualEffectView, NSWindow, NSWindowCollectionBehavior, NSWindowStyleMask,
    };
    use objc2_core_services::keyDirectObject;
    use objc2_foundation::{
        MainThreadMarker, NSAppleEventDescriptor, NSAppleEventManager, NSBundle, NSPoint, NSRect,
        NSSize, NSString,
    };

    let mtm = MainThreadMarker::new().expect("a harness-less test owns the main thread");
    let app = NSApplication::sharedApplication(mtm);

    let (x, y, width, height) = work_area_at(0, 0).expect("the primary screen");
    assert!(width > 0 && height > 0, "{width}x{height}");
    assert!(
        y >= 0,
        "the menu bar pushes the work area down, never up: {y}"
    );
    assert_eq!(
        work_area_at(i32::MAX / 2, i32::MAX / 2),
        Some((x, y, width, height)),
        "a point on no screen is placed on the first one"
    );
    let (cx, cy) = cursor().expect("a pointer somewhere");
    assert!(cx > i32::MIN && cy > i32::MIN);

    // SAFETY: made and used on the main thread, never shown, dropped at the end.
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(10.0, 10.0)),
            NSWindowStyleMask::Borderless,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    let view = window.contentView().expect("a content view");
    let handle = Retained::as_ptr(&view) as isize;
    keep_off_the_taskbar(handle, 10.0);
    assert_eq!(window.level(), NSFloatingWindowLevel);
    let behaviour = window.collectionBehavior();
    assert!(behaviour.contains(NSWindowCollectionBehavior::CanJoinAllSpaces));
    assert!(behaviour.contains(NSWindowCollectionBehavior::FullScreenAuxiliary));
    assert!(!window.isOpaque(), "the corners are drawn by the layer");
    assert!(window.hasShadow());
    let layer = view.layer().expect("a layer to round");
    assert_eq!(layer.cornerRadius(), 10.0);
    assert!(layer.masksToBounds());

    let _ = reduces_transparency();
    assert!(wear_glass(handle, true, 14.0));
    let children = window.childWindows().expect("the glass behind the picker");
    assert_eq!(children.len(), 1);
    let glass = children.iter().next().expect("one child");
    assert_eq!(
        glass.frame(),
        window.frame(),
        "the glass covers the picker exactly"
    );
    assert_eq!(glass.level(), window.level());
    assert!(
        glass.ignoresMouseEvents(),
        "clicks go through to the picker"
    );
    assert!(!glass.hasShadow(), "the picker casts the only shadow");
    let read =
        |window: &NSWindow| window.isAccessibilityElement() || !window.isAccessibilityHidden();
    assert!(!read(&glass), "VoiceOver would call the glass empty");
    assert!(read(&window), "and the picker is the one it reads");
    let material = glass.contentView().expect("the material");
    // Only named where it exists: naming the class on a macOS before 26 panics.
    let as_glass = |material: &objc2_app_kit::NSView| {
        liquid_glass()
            .then(|| material.downcast_ref::<NSGlassEffectView>())
            .flatten()
            .map(NSGlassEffectView::cornerRadius)
    };
    let corner = |material: &objc2_app_kit::NSView| {
        as_glass(material)
            .unwrap_or_else(|| material.layer().expect("a rounded layer").cornerRadius())
    };
    assert_eq!(as_glass(&material).is_some(), liquid_glass());
    assert_eq!(
        material.downcast_ref::<NSVisualEffectView>().is_some(),
        !liquid_glass()
    );
    assert_eq!(corner(&material), 14.0);
    let tone =
        |material: &objc2_app_kit::NSView| material.appearance().map(|a| a.name().to_string());
    assert_eq!(tone(&material).as_deref(), Some("NSAppearanceNameDarkAqua"));
    assert!(wear_glass(handle, false, 10.0));
    assert_eq!(
        window.childWindows().map(|c| c.len()),
        Some(1),
        "worn again, the same glass is brought up to date"
    );
    assert_eq!(corner(&material), 10.0);
    assert_eq!(tone(&material).as_deref(), Some("NSAppearanceNameAqua"));

    let grown = NSRect::new(NSPoint::new(50.0, 450.0), NSSize::new(10.0, 50.0));
    window.setFrame_display(grown, false);
    let drawn = window.convertRectToScreen(view.frame());
    assert_eq!(drawn.size.height, 50.0);
    assert_eq!(
        glass.frame(),
        drawn,
        "the glass follows what the picker draws"
    );

    take_off_glass(handle);
    assert_eq!(
        window.childWindows().map(|c| c.len()).unwrap_or_default(),
        0,
        "the painted sheet has no glass behind it"
    );

    // SAFETY: made and used on the main thread, never shown, dropped at the end.
    let bear = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(10.0, 10.0)),
            NSWindowStyleMask::Borderless,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    let bear_view = bear.contentView().expect("a content view");
    let bear_handle = Retained::as_ptr(&bear_view) as isize;
    tuck_beside(bear_handle, handle, true);
    assert_eq!(
        bear.level(),
        window.level(),
        "the head shares the picker's level"
    );
    assert!(bear.ignoresMouseEvents());
    assert!(!bear.hasShadow());
    assert!(!read(&bear), "VoiceOver would call the bear empty");
    tuck_beside(bear_handle, handle, false);
    assert_eq!(
        bear.level(),
        window.level() + 1,
        "the paws stay over a picker that takes the keyboard"
    );

    let window_handle = Retained::as_ptr(&window) as isize;
    let named = |window: &NSWindow| window.appearance().map(|a| a.name().to_string());
    dress_window(window_handle, Some(true));
    assert_eq!(named(&window).as_deref(), Some("NSAppearanceNameDarkAqua"));
    dress_window(window_handle, Some(false));
    assert_eq!(named(&window).as_deref(), Some("NSAppearanceNameAqua"));
    dress_window(window_handle, None);
    assert_eq!(named(&window), None, "following the system again");

    let webkit = NSBundle::bundleWithPath(&NSString::from_str(
        "/System/Library/Frameworks/WebKit.framework",
    ))
    .expect("WebKit");
    // SAFETY: a system framework, loaded on the main thread and never unloaded.
    assert!(unsafe { webkit.load() });
    let class = AnyClass::get(c"WKWebView").expect("WKWebView");
    // SAFETY: `new` hands over an owned web view, made and dropped on the main thread.
    let page: Retained<NSView> = unsafe { msg_send![class, new] };
    color_behind_the_page(window_handle, Some((25, 26, 31)));
    let holder = NSView::new(mtm);
    holder.addSubview(&page);
    window.contentView().expect("content").addSubview(&holder);
    let srgb = AnyClass::get(c"NSColorSpace").expect("NSColorSpace");
    let behind = || {
        // SAFETY: the getter answers a color; it is converted before its components are read.
        unsafe {
            let color: Retained<NSColor> = msg_send![&*page, underPageBackgroundColor];
            let space: Retained<AnyObject> = msg_send![srgb, sRGBColorSpace];
            let color: Retained<NSColor> = msg_send![&*color, colorUsingColorSpace: &*space];
            let red: f64 = msg_send![&*color, redComponent];
            let green: f64 = msg_send![&*color, greenComponent];
            let blue: f64 = msg_send![&*color, blueComponent];
            [red, green, blue]
        }
    };
    let is = |bytes: [u8; 3]| {
        behind()
            .iter()
            .zip(bytes)
            .all(|(part, byte)| (part - f64::from(byte) / 255.0).abs() < 0.01)
    };
    for said in [(25, 26, 31), (255, 255, 255), (200, 30, 120)] {
        color_behind_the_page(window_handle, Some(said));
        assert!(is(said.into()), "{said:?} reads back as {:?}", behind());
    }
    color_behind_the_page(window_handle, None);
    assert!(!is([200, 30, 120]), "the page says its own again");
    holder.removeFromSuperview();

    assert!(!is_in_front(handle), "never ordered front");
    let_whoever_opens_next_come_forward();
    assert_eq!(
        app.activationPolicy(),
        NSApplicationActivationPolicy::Accessory
    );

    let seen: Rc<RefCell<Vec<Event>>> = Rc::new(RefCell::new(Vec::new()));
    let listening = {
        let seen = Rc::clone(&seen);
        listen(move |event| seen.borrow_mut().push(event)).expect("a listener on the main thread")
    };
    let link = NSAppleEventDescriptor::appleEventWithEventClass_eventID_targetDescriptor_returnID_transactionID(
        0x4755_524C, 0x4755_524C, None, -1, 0,
    );
    link.setParamDescriptor_forKeyword(
        &NSAppleEventDescriptor::descriptorWithString(&NSString::from_str("https://example.com/x")),
        keyDirectObject,
    );
    let reply = NSAppleEventDescriptor::nullDescriptor();
    let deliver = || {
        // SAFETY: both descriptors outlive the call; the handler takes no ref con.
        unsafe {
            NSAppleEventManager::sharedAppleEventManager()
                .dispatchRawAppleEvent_withRawReply_handlerRefCon(
                    NonNull::new(link.aeDesc().cast_mut()).expect("an event"),
                    NonNull::new(reply.aeDesc().cast_mut()).expect("a reply"),
                    std::ptr::null_mut(),
                )
        }
    };
    assert_eq!(deliver(), 0, "the handler took the event");
    assert_eq!(
        *seen.borrow(),
        vec![Event::Link("https://example.com/x".to_owned())]
    );
    drop(listening);
    assert_ne!(deliver(), 0, "the handler leaves with the listener");
    assert_eq!(seen.borrow().len(), 1);

    println!("main thread: window, screen and events behave");
}
