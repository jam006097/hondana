#import <AppKit/AppKit.h>
#import <WebKit/WebKit.h>

static NSString *const kPress =
    @"document.querySelector('.banner.update .install-update')?.click()";

static void pressIn(NSView *view) {
  if ([view isKindOfClass:WKWebView.class]) {
    WKWebView *page = (WKWebView *)view;
    if ([page.URL.scheme isEqualToString:@"tauri"]) {
      [page evaluateJavaScript:kPress completionHandler:nil];
    }
  }
  for (NSView *child in view.subviews) pressIn(child);
}

__attribute__((constructor)) static void start(void) {
  if (!getenv("HONDANA_PRESS_UPDATE")) return;
  dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 10 * NSEC_PER_SEC),
                 dispatch_get_main_queue(), ^{
                   for (NSWindow *window in NSApp.windows) {
                     pressIn(window.contentView);
                   }
                 });
}
