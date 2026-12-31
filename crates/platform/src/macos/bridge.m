// AppKit objects stay on this side of the boundary. All returned buffers belong to the caller.
#import <AppKit/AppKit.h>
#import <CoreServices/CoreServices.h>
#import <PDFKit/PDFKit.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>

static NSURL *fileURL(const char *path) {
    return [NSURL fileURLWithFileSystemRepresentation:path isDirectory:NO relativeToURL:nil];
}

bool folio_quarantine(const char *path, const char *source) {
    @autoreleasepool {
        NSDictionary *properties = @{
            (__bridge NSString *)kLSQuarantineTypeKey: (__bridge NSString *)kLSQuarantineTypeWebDownload,
            (__bridge NSString *)kLSQuarantineDataURLKey: [NSURL URLWithString:@(source)],
            (__bridge NSString *)kLSQuarantineAgentNameKey: @"Folio",
            (__bridge NSString *)kLSQuarantineTimeStampKey: NSDate.date
        };
        return [fileURL(path) setResourceValue:properties forKey:NSURLQuarantinePropertiesKey error:nil];
    }
}

char *arke_trash(const char *path, char **message) {
    @autoreleasepool {
        NSURL *dest = nil;
        NSError *error = nil;
        if (![NSFileManager.defaultManager trashItemAtURL:fileURL(path) resultingItemURL:&dest error:&error]) {
            *message = strdup((error.localizedDescription ?: @"Trash unavailable").UTF8String);
            return NULL;
        }
        return dest.fileSystemRepresentation ? strdup(dest.fileSystemRepresentation) : NULL;
    }
}

char *arke_locale(bool language) {
    @autoreleasepool {
        NSString *value = language ? NSLocale.preferredLanguages.firstObject : NSLocale.currentLocale.localeIdentifier;
        return value ? strdup(value.UTF8String) : NULL;
    }
}

double arke_click_time(void) { @autoreleasepool { return NSEvent.doubleClickInterval; } }

char *arke_pick(const char *title, const char *folder, const char *patterns) {
    __block char *result = NULL;
    void (^choose)(void) = ^{
        @autoreleasepool {
            NSOpenPanel *dialog = [NSOpenPanel openPanel];
            dialog.title = @(title);
            if (folder) dialog.directoryURL = fileURL(folder);
            if (!patterns) {
                dialog.canChooseDirectories = YES;
                dialog.canChooseFiles = NO;
                dialog.canCreateDirectories = NO;
            } else if (@available(macOS 11.0, *)) {
                NSMutableArray *types = [NSMutableArray array];
                for (NSString *pattern in [@(patterns) componentsSeparatedByString:@";"]) {
                    if (![pattern hasPrefix:@"*."] || [pattern isEqual:@"*.*"]) continue;
                    UTType *type = [UTType typeWithFilenameExtension:[pattern substringFromIndex:2]];
                    if (type) [types addObject:type];
                }
                if (types.count) dialog.allowedContentTypes = types;
            }
            if ([dialog runModal] == NSModalResponseOK && dialog.URL.fileSystemRepresentation)
                result = strdup(dialog.URL.fileSystemRepresentation);
        }
    };
    if (NSThread.isMainThread) choose(); else dispatch_sync(dispatch_get_main_queue(), choose);
    return result;
}

uint32_t arke_sequence(void) { @autoreleasepool { return (uint32_t)NSPasteboard.generalPasteboard.changeCount; } }

bool arke_has_files(void) {
    @autoreleasepool {
        return [NSPasteboard.generalPasteboard canReadObjectForClasses:@[NSURL.class]
            options:@{NSPasteboardURLReadingFileURLsOnlyKey:@YES}];
    }
}

bool arke_write(const char **paths, size_t count, const char *text, uint32_t *sequence) {
    @autoreleasepool {
        NSMutableArray *items = [NSMutableArray array];
        if (text) [items addObject:@(text)];
        for (size_t i=0; i<count; ++i) [items addObject:fileURL(paths[i])];
        if (!items.count) return false;
        NSPasteboard *board = NSPasteboard.generalPasteboard;
        [board clearContents];
        if (![board writeObjects:items]) return false;
        *sequence = (uint32_t)board.changeCount;
        return true;
    }
}

void arke_clear(uint32_t sequence) {
    @autoreleasepool {
        NSPasteboard *board = NSPasteboard.generalPasteboard;
        if ((uint32_t)board.changeCount == sequence) [board clearContents];
    }
}

static void *copyBytes(NSData *data, size_t *size) {
    if (!data.length) return NULL;
    void *buf = malloc(data.length);
    if (!buf) return NULL;
    *size = data.length;
    memcpy(buf, data.bytes, *size);
    return buf;
}

void *arke_files(size_t *size, uint32_t *sequence) {
    @autoreleasepool {
        NSPasteboard *board = NSPasteboard.generalPasteboard;
        *sequence = (uint32_t)board.changeCount;
        NSArray *urls = [board readObjectsForClasses:@[NSURL.class]
            options:@{NSPasteboardURLReadingFileURLsOnlyKey:@YES}];
        NSMutableData *bytes = [NSMutableData data];
        for (NSURL *url in urls) {
            const char *name = url.fileSystemRepresentation;
            if (name && *name == '/') [bytes appendBytes:name length:strlen(name)+1];
        }
        return *sequence == (uint32_t)board.changeCount ? copyBytes(bytes, size) : NULL;
    }
}

// Rasterize PDF pages and file icons at the requested size, independent of screen scale.
void *arke_bitmap(const char *path, uint32_t page, uint32_t width, uint32_t height,
                  uint32_t *pages, size_t *size) {
    @autoreleasepool {
        NSImage *image;
        if (pages) {
            PDFDocument *doc = [[PDFDocument alloc] initWithURL:fileURL(path)];
            if (!doc || page >= doc.pageCount) return NULL;
            *pages = (uint32_t)doc.pageCount;
            PDFPage *pdf = [doc pageAtIndex:page];
            NSSize box = [pdf boundsForBox:kPDFDisplayBoxCropBox].size;
            if (pdf.rotation % 180) box = NSMakeSize(box.height, box.width);
            if (!(box.width > 0 && box.height > 0)) return NULL;
            CGFloat scale = MIN(width/box.width,height/box.height);
            if (!isfinite(scale*box.width) || !isfinite(scale*box.height)) return NULL;
            width = MAX(1,round(box.width*scale));
            height = MAX(1,round(box.height*scale));
            image = [pdf thumbnailOfSize:NSMakeSize(width,height) forBox:kPDFDisplayBoxCropBox];
        } else {
            image = [NSWorkspace.sharedWorkspace iconForFile:fileURL(path).path];
        }
        if (!image) return NULL;
        NSBitmapImageRep *rep = [[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL
            pixelsWide:width pixelsHigh:height bitsPerSample:8 samplesPerPixel:4 hasAlpha:YES
            isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:0 bitsPerPixel:0];
        NSGraphicsContext *context = [NSGraphicsContext graphicsContextWithBitmapImageRep:rep];
        if (!context) return NULL;
        [NSGraphicsContext saveGraphicsState];
        NSGraphicsContext.currentContext = context;
        [image drawInRect:NSMakeRect(0,0,width,height) fromRect:NSZeroRect operation:NSCompositingOperationCopy fraction:1];
        [NSGraphicsContext restoreGraphicsState];
        return copyBytes([rep representationUsingType:NSBitmapImageFileTypePNG properties:@{}], size);
    }
}

char *arke_restore_folder(const char *title) {
    __block char *result = NULL;
    void (^choose)(void) = ^{
        @autoreleasepool {
            NSOpenPanel *panel = NSOpenPanel.openPanel;
            panel.title = @(title);
            panel.canChooseFiles = NO;
            panel.canChooseDirectories = YES;
            panel.canCreateDirectories = YES;
            if ([panel runModal] == NSModalResponseOK && panel.URL.fileSystemRepresentation)
                result = strdup(panel.URL.fileSystemRepresentation);
        }
    };
    if (NSThread.isMainThread) choose(); else dispatch_sync(dispatch_get_main_queue(), choose);
    return result;
}

// Called only after the user selects the Finder integration in the Trash page.
// The script is constant and read-only. No path or other user input is interpolated.
void *arke_finder_trash(size_t *size, bool *success) {
    __block NSData *listing = nil;
    void (^readTrash)(void) = ^{
        @autoreleasepool {
            NSString *source = @"with timeout of 5 seconds\n"
                @"tell application id \"com.apple.finder\" to get URL of every item of trash\n"
                @"end timeout";
            NSAppleScript *script = [[NSAppleScript alloc] initWithSource:source];
            NSDictionary *error = nil;
            NSAppleEventDescriptor *reply = [script executeAndReturnError:&error];
            if (!reply || error || reply.descriptorType != typeAEList) return;
            NSMutableData *names = [NSMutableData data];
            for (NSInteger i = 1; i <= reply.numberOfItems; i++) {
                NSString *value = [reply descriptorAtIndex:i].stringValue;
                NSURL *url = value ? [NSURL URLWithString:value] : nil;
                if (!url.isFileURL || !url.fileSystemRepresentation) return;
                [names appendBytes:url.hasDirectoryPath ? "d" : "f" length:1];
                [names appendBytes:url.fileSystemRepresentation length:strlen(url.fileSystemRepresentation)+1];
            }
            listing = names;
        }
    };
    if (NSThread.isMainThread) readTrash(); else dispatch_sync(dispatch_get_main_queue(), readTrash);
    *success = listing != nil;
    return copyBytes(listing, size);
}

char *folio_user_folder(const char *name) {
    @autoreleasepool {
        NSDictionary *folders = @{@"Desktop": @(NSDesktopDirectory),
                                  @"Documents": @(NSDocumentDirectory),
                                  @"Downloads": @(NSDownloadsDirectory),
                                  @"Pictures": @(NSPicturesDirectory),
                                  @"Music": @(NSMusicDirectory),
                                  @"Movies": @(NSMoviesDirectory)};
        NSNumber *kind = folders[@(name)];
        if (!kind) return NULL;
        NSURL *url = [NSFileManager.defaultManager URLForDirectory:kind.unsignedIntegerValue
                       inDomain:NSUserDomainMask appropriateForURL:nil create:NO error:NULL];
        return url.fileSystemRepresentation ? strdup(url.fileSystemRepresentation) : NULL;
    }
}

char *folio_application_path(const char *path) {
    @autoreleasepool {
        NSURL *app = [NSWorkspace.sharedWorkspace URLForApplicationToOpenURL:fileURL(path)];
        return app.fileSystemRepresentation ? strdup(app.fileSystemRepresentation) : NULL;
    }
}

char *folio_default_app(const char *path) {
    @autoreleasepool {
        NSURL *app = [NSWorkspace.sharedWorkspace URLForApplicationToOpenURL:fileURL(path)];
        if (!app) return NULL;
        NSString *label = [NSFileManager.defaultManager displayNameAtPath:app.path];
        if ([label.pathExtension.lowercaseString isEqualToString:@"app"])
            label = label.stringByDeletingPathExtension;
        return label.UTF8String ? strdup(label.UTF8String) : NULL;
    }
}
