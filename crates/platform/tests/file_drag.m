// AppKit contract used by Folio's GPUI file drag. This uses a private pasteboard,
// never the user's clipboard or an external upload. Run as documented in UPSTREAM_SYNC.
#import <AppKit/AppKit.h>
#include <assert.h>

int main(void) {
    @autoreleasepool {
        NSFileManager *fm = NSFileManager.defaultManager;
        NSString *root = [NSTemporaryDirectory() stringByAppendingPathComponent:NSUUID.UUID.UUIDString];
        assert([fm createDirectoryAtPath:root withIntermediateDirectories:YES attributes:nil error:nil]);
        NSPasteboard *board = [NSPasteboard pasteboardWithUniqueName];
        NSArray *names = @[@"УП #1 100%?.txt", @"東京 & 🗂.png", @"folder + space"];
        NSMutableArray<NSURL *> *urls = [NSMutableArray array];
        for (NSString *name in names) {
            NSString *path = [root stringByAppendingPathComponent:name];
            BOOL folder = [name isEqualToString:names.lastObject];
            if (folder) {
                assert([fm createDirectoryAtPath:path withIntermediateDirectories:NO attributes:nil error:nil]);
            } else {
                assert([fm createFileAtPath:path contents:[NSData data] attributes:nil]);
            }
            NSURL *url = [NSURL fileURLWithFileSystemRepresentation:path.fileSystemRepresentation
                                                        isDirectory:folder relativeToURL:nil];
            NSDraggingItem *item = [[NSDraggingItem alloc] initWithPasteboardWriter:url];
            [urls addObject:item.item];
        }
        assert([board writeObjects:urls]);
        NSArray<NSPasteboardItem *> *items = board.pasteboardItems;
        assert(items.count == names.count);
        for (NSUInteger i = 0; i < names.count; ++i) {
            NSString *wire = [items[i] stringForType:@"public.file-url"];
            assert(wire);
            NSURL *url = [NSURL URLWithString:wire];
            assert(url.isFileURL && [url.path isEqualToString:urls[i].path]);
            assert([fm fileExistsAtPath:url.path]);
        }
        [board releaseGlobally];
        assert([fm removeItemAtPath:root error:nil]);
        puts("PASS AppKit: three public.file-url items, round-trip and sources intact");
    }
    return 0;
}
