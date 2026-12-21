// Run on macOS with clang -fobjc-arc -fblocks -framework AppKit swipes.m -o /tmp/folio-swipes
#import "../src/macos/swipes.m"
#include <assert.h>

// AppKit's touch and swipe samples have read-only fields. Feed the recognizer
// deterministic samples directly, without injecting input into other apps.
@interface Finger : NSObject
@property(nonatomic) NSTouchPhase phase;
@property(nonatomic) NSPoint normalizedPosition;
@property(nonatomic, strong) NSNumber *identity;
@end
@implementation Finger
- (NSTouchType)type { return NSTouchTypeIndirect; }
- (BOOL)isResting { return NO; }
@end

@interface Swipe : NSObject
@property(nonatomic) CGFloat deltaX, deltaY;
@property(nonatomic) NSEventPhase phase;
@property(nonatomic) NSTimeInterval timestamp;
@end
@implementation Swipe
@end

static NSSet *sample(int count, CGFloat dx, CGFloat dy) {
    NSMutableSet *touches = [NSMutableSet set];
    for (int i = 0; i < count; ++i) {
        Finger *finger = [Finger new];
        finger.identity = @(i);
        finger.phase = (dx || dy) ? NSTouchPhaseMoved : NSTouchPhaseBegan;
        finger.normalizedPosition = NSMakePoint(0.3 + i * 0.08 + dx, 0.5 + dy);
        [touches addObject:finger];
    }
    return touches;
}

int main(void) {
    @autoreleasepool {
        FolioPageSwipe *s = [FolioPageSwipe new];
        assert([s touches:sample(2,0,0) time:1] == FolioNone);
        assert([s touches:sample(2,0.2,0) time:1.1] == FolioNone);
        assert([s touches:sample(3,0,0) time:2] == FolioNone);
        assert([s touches:sample(3,0.01,0) time:2.1] == FolioNone);
        assert([s touches:sample(3,0.12,0.01) time:2.2] == FolioForward);
        assert([s touches:sample(3,0.2,0.01) time:2.3] == FolioNone);
        assert([s touches:sample(0,0,0) time:3] == FolioNone);
        Swipe *native = [Swipe new];
        native.timestamp = 3.02;
        native.deltaX = 1; // Left
        assert([s swipe:(id)native] == FolioNone);
        assert([s touches:sample(3,0,0) time:4] == FolioNone);
        assert([s touches:sample(3,-0.12,0) time:4.1] == FolioBack);
        assert([s touches:sample(3,0,0) time:5] == FolioNone);
        assert([s touches:sample(3,0.08,0.2) time:5.1] == FolioNone);
        assert([s touches:sample(4,0,0) time:6] == FolioNone);
        assert([s touches:sample(3,0.1,0) time:6.1] == FolioNone);
        assert([s touches:sample(3,0.2,0) time:6.2] == FolioNone);
        assert([s touches:sample(0,0,0) time:6.3] == FolioNone);
        native.timestamp = 7;
        assert([s swipe:(id)native] == FolioNone);
        assert([s touches:sample(2,0,0) time:8] == FolioNone);
        assert([s touches:sample(2,0.2,0) time:8.1] == FolioNone);
        native.timestamp = 8.12;
        assert([s swipe:(id)native] == FolioNone);
        assert([s touches:sample(3,0,0) time:9] == FolioNone);
        // A native swipe has the opposite sign to raw finger movement.
        native.timestamp = 9.05;
        assert([s swipe:(id)native] == FolioBack);
        assert([s touches:sample(3,0.2,0) time:9.1] == FolioNone);
        assert([s touches:sample(3,0,0) time:10] == FolioNone);
        assert([s touches:sample(0,0,0) time:10.05] == FolioNone);
        native.timestamp = 10.1;
        native.phase = NSEventPhaseEnded;
        native.deltaX = -1; // Right
        assert([s swipe:(id)native] == FolioForward);
        // A left swipe already handled through touches cannot step back twice.
        assert([s touches:sample(3,0,0) time:11] == FolioNone);
        assert([s touches:sample(3,-0.1,0) time:11.1] == FolioBack);
        native.timestamp = 11.12;
        native.deltaX = 1;
        assert([s swipe:(id)native] == FolioNone);
        assert([s touches:sample(3,0,0) time:12] == FolioNone);
        native.timestamp = 12.1;
        native.phase = NSEventPhaseCancelled;
        assert([s swipe:(id)native] == FolioNone);
    }
    return 0;
}
