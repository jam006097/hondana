#import <AppKit/AppKit.h>

static void after(double seconds, dispatch_block_t work) {
  dispatch_after(dispatch_time(DISPATCH_TIME_NOW, seconds * NSEC_PER_SEC),
                 dispatch_get_main_queue(), work);
}

static void hideInDock(void) {
  for (NSWindow *window in NSApp.windows) {
    if (window.isVisible) [window miniaturize:nil];
  }
}

static void tellWhetherHidden(void) {
  for (NSWindow *window in NSApp.windows) {
    if (window.isMiniaturized) {
      puts("live-check dock hidden");
      fflush(stdout);
      return;
    }
  }
}

static void press(NSString *title) {
  for (NSMenuItem *top in NSApp.mainMenu.itemArray) {
    NSInteger index = [top.submenu indexOfItemWithTitle:title];
    if (top.submenu && index >= 0) {
      [top.submenu performActionForItemAtIndex:index];
      return;
    }
  }
}

__attribute__((constructor)) static void start(void) {
  const char *asked = getenv("HONDANA_PRESS_MENU");
  if (!asked) return;
  NSString *title = @(asked);
  after(7, ^{ hideInDock(); });
  after(9, ^{
    tellWhetherHidden();
    press(title);
  });
}
