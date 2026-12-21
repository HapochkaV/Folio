// Only workspace views opt into indirect (trackpad) touches. The monitor
// is local to this app and does not intercept scroll-wheel events.
#import <AppKit/AppKit.h>
#import <objc/runtime.h>

typedef NS_ENUM(NSInteger, FolioDirection) {
    FolioBack = -1, FolioNone = 0, FolioForward = 1
};

// Physical finger movement in trackpad coordinates: left goes back, right goes forward.
static FolioDirection directionForMotion(CGFloat dx) {
    return dx < 0 ? FolioBack : dx > 0 ? FolioForward : FolioNone;
}

@interface FolioPageSwipe : NSObject
- (FolioDirection)touches:(NSSet<NSTouch *> *)touches time:(NSTimeInterval)now;
- (FolioDirection)swipe:(NSEvent *)event;
@end

@implementation FolioPageSwipe {
    NSMutableDictionary *_starts;
    BOOL _finished;
    NSTimeInterval _threeUntil;
}

- (FolioDirection)touches:(NSSet<NSTouch *> *)touches time:(NSTimeInterval)now {
    NSUInteger count = 0;
    BOOL fresh = YES;
    for (NSTouch *touch in touches) {
        if (touch.type != NSTouchTypeIndirect || touch.resting) continue;
        if (touch.phase & NSTouchPhaseTouching) {
            ++count;
            if (touch.phase != NSTouchPhaseBegan) fresh = NO;
        }
    }
    if (!count || fresh) {
        // A new contact sequence cannot reuse the last swipe's finger count.
        if (count) _threeUntil = 0;
        _finished = NO;
        _starts = nil;
        if (!count) return FolioNone;
    }
    // Once a fourth finger joins, lifting it must not turn a system
    // gesture into a page swipe. Ignore the rest of this contact sequence.
    if (count > 3) _finished = YES;
    if (_finished) _threeUntil = 0;
    if (_finished || count != 3) {
        _starts = nil;
        return FolioNone;
    }
    // A native swipe can arrive just after the fingers lift or AppKit
    // takes over a touch sequence. Do not trust a swipe with no finger count.
    _threeUntil = now + 0.25;
    BOOL beginning = !_starts;
    if (beginning) _starts = [NSMutableDictionary dictionaryWithCapacity:3];
    FolioDirection direction = FolioNone;
    for (NSTouch *touch in touches) {
        if (touch.type != NSTouchTypeIndirect || touch.resting ||
            !(touch.phase & NSTouchPhaseTouching)) continue;
        NSPoint point = touch.normalizedPosition;
        if (beginning) {
            _starts[touch.identity] = [NSValue valueWithPoint:point];
            continue;
        }
        NSValue *start = _starts[touch.identity];
        if (!start) {
            _finished = YES;
            return FolioNone;
        }
        CGFloat dx = point.x - start.pointValue.x;
        CGFloat dy = point.y - start.pointValue.y;
        // All three fingers must travel together, at least 6% of the
        // trackpad's width. A tap, pinch or vertical swipe cannot qualify.
        if (fabs(dx) < 0.06 || fabs(dx) < 1.5 * fabs(dy)) return FolioNone;
        FolioDirection next = directionForMotion(dx);
        if (direction && direction != next) return FolioNone;
        direction = next;
    }
    if (direction) {
        _finished = YES;
        _threeUntil = 0;
    }
    return direction;
}

- (FolioDirection)swipe:(NSEvent *)event {
    // Require a matching three-finger sequence and consume it only once.
    if (_finished || !_threeUntil || event.timestamp > _threeUntil ||
        (event.phase != NSEventPhaseNone && event.phase != NSEventPhaseEnded) ||
        fabs(event.deltaX) <= fabs(event.deltaY)) return FolioNone;
    _threeUntil = 0;
    _finished = YES;
    // NSEventTypeSwipe reports +1 for left and -1 for right (NSEvent.h),
    // the opposite sign to the change in NSTouch.normalizedPosition.x.
    return directionForMotion(-event.deltaX);
}
@end

static char trackerKey;

void folio_enable_swipes(void *nativeView) {
    NSView *view = (__bridge NSView *)nativeView;
    if (!view.window) return;
    view.allowedTouchTypes |= NSTouchTypeMaskIndirect;
    objc_setAssociatedObject(view.window, &trackerKey, [FolioPageSwipe new],
                             OBJC_ASSOCIATION_RETAIN_NONATOMIC);
}

void folio_watch_swipes(void (*send)(NSInteger, bool)) {
    static id monitor;
    if (monitor) return;
    monitor = [NSEvent addLocalMonitorForEventsMatchingMask:NSEventMaskSwipe | NSEventMaskGesture
        handler:^NSEvent *(NSEvent *event) {
            NSWindow *window = event.window ?: NSApp.keyWindow;
            if (!window || window != NSApp.keyWindow || NSEvent.pressedMouseButtons) return event;
            FolioPageSwipe *tracker = objc_getAssociatedObject(window, &trackerKey);
            if (!tracker) return event;
            BOOL native = event.type == NSEventTypeSwipe;
            FolioDirection direction = native ? [tracker swipe:event]
                : [tracker touches:event.allTouches time:event.timestamp];
            if (direction) send(window.windowNumber, direction == FolioBack);
            // Keep ordinary touch delivery intact. GPUI turns native horizontal
            // swipes into mouse downs, which would process the gesture twice.
            if (native && fabs(event.deltaX) > fabs(event.deltaY)) return nil;
            return event;
        }];
}
