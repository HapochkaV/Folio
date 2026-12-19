// All access is on GPUI's AppKit thread. Use a window number, never a borrowed
// NSView pointer, across a deferred placement or a popup's dismissal.
#import <AppKit/AppKit.h>

NSInteger folioWindowNumber(void *view) {
    return [(__bridge NSView *)view window].windowNumber;
}

static CGFloat desktopTop(void) {
    return NSMaxY(NSScreen.screens.firstObject.frame);
}

void folioOrigin(NSInteger number, double *xy) {
    NSWindow *window = [NSApp windowWithWindowNumber:number];
    NSRect rect = [window convertRectToScreen:window.contentView.bounds];
    xy[0] = NSMinX(rect);
    xy[1] = desktopTop() - NSMaxY(rect);
}

bool folioScreen(size_t index, int32_t *out) {
    NSArray<NSScreen *> *screens = NSScreen.screens;
    if (index >= screens.count) return false;
    NSScreen *s = screens[index];
    NSRect rects[] = {s.frame, s.visibleFrame};
    for (size_t i = 0; i < 2; ++i) {
        NSRect r = rects[i];
        out[i*4] = (int32_t)NSMinX(r);
        out[i*4+1] = (int32_t)(desktopTop() - NSMaxY(r));
        out[i*4+2] = (int32_t)NSWidth(r);
        out[i*4+3] = (int32_t)NSHeight(r);
    }
    return true;
}

bool folioKeyWindow(NSInteger number) {
    return NSApp.active && NSApp.keyWindow.windowNumber == number;
}

void folioPlaceMenu(NSInteger number, int x, int y, int width, int height) {
    NSPanel *panel = (NSPanel *)[NSApp windowWithWindowNumber:number];
    if (![panel isKindOfClass:NSPanel.class] || !(panel.styleMask & NSWindowStyleMaskNonactivatingPanel)) return;
    if (!panel.visible) {
        panel.styleMask = NSWindowStyleMaskBorderless | NSWindowStyleMaskNonactivatingPanel;
        panel.becomesKeyOnlyIfNeeded = YES;
        panel.hasShadow = NO;
        panel.opaque = NO;
        panel.backgroundColor = NSColor.clearColor;
        panel.animationBehavior = NSWindowAnimationBehaviorNone;
        panel.acceptsMouseMovedEvents = YES;
    }
    [panel setFrame:NSMakeRect(x, desktopTop() - y - height, width, height) display:YES];
    if (!panel.visible) [panel orderFront:nil];
}

void folioIgnoreMenu(NSInteger number) {
    NSWindow *window = [NSApp windowWithWindowNumber:number];
    if (window.styleMask & NSWindowStyleMaskNonactivatingPanel) window.ignoresMouseEvents = YES;
}
