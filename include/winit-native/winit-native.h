#ifndef WINIT_NATIVE_H
#define WINIT_NATIVE_H

#include <stdbool.h>
#include <stdint.h>

typedef struct winit_Window winit_Window;
typedef struct winit_EventLoop winit_EventLoop;
typedef struct winit_ActiveEventLoop winit_ActiveEventLoop;

typedef struct {
  const char *title;
  uint32_t width;
  uint32_t height;
  bool resizable;
} winit_WindowAttributes;

typedef enum {
  WINIT_WINDOW_EVENT_CLOSE_REQUESTED,
} winit_WindowEventType;

typedef struct {
  uint64_t window_id;
  winit_WindowEventType type;
} winit_WindowEvent;

typedef void (*winit_ResumedCallback)(const winit_ActiveEventLoop *event_loop,
                                      void *user_data);

typedef void (*winit_WindowEventCallback)(
    const winit_ActiveEventLoop *event_loop, winit_WindowEvent window_event,
    void *user_data);

typedef struct {
  void *user_data;
  winit_ResumedCallback resumed;
  winit_WindowEventCallback window_event;
} winit_WindowCallbacks;

typedef enum {
  WINIT_NONE = 1,
  WINIT_OK = 0,
  WINIT_ERR_NULLPTR = -1,
  WINIT_ERR_EVENT_LOOP = -2,
  WINIT_ERR_OS = -3,
} winit_Result;

typedef enum {
  WINIT_HANDLE_WAYLAND,
  WINIT_HANDLE_XLIB,
  WINIT_HANDLE_XCB,
  WINIT_HANDLE_WIN32,
  WINIT_HANDLE_APPKIT,
} winit_HandleType;

typedef struct {
  void *surface;
  void *display;
} winit_WaylandHandle;
typedef struct {
  uint64_t window;
  void *display;
} winit_XlibHandle;
typedef struct {
  uint32_t window;
  void *connection;
} winit_XcbHandle;
typedef struct {
  uintptr_t hwnd;
  uintptr_t hinstance;
} winit_Win32Handle;

typedef struct {
  winit_HandleType type;
  union {
    winit_WaylandHandle wayland;
    winit_XlibHandle xlib;
    winit_XcbHandle xcb;
    winit_Win32Handle win32;
  } data;
} winit_WindowHandle;

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

winit_WindowAttributes winit_WindowAttributes_default();

winit_EventLoop *winit_EventLoop_new();
winit_Result winit_EventLoop_run(winit_EventLoop *event_loop,
                                 winit_WindowCallbacks callbacks);
winit_Result winit_EventLoop_exit(const winit_ActiveEventLoop *event_loop);
void winit_EventLoop_drop(winit_EventLoop *event_loop);

winit_Window *winit_Window_new(const winit_ActiveEventLoop *active_event_loop,
                               winit_WindowAttributes window_attributes);
uint64_t winit_Window_id(const winit_Window *window);
winit_Result winit_Window_handle(const winit_Window* window, winit_WindowHandle* out_handle);
void winit_Window_drop(winit_Window *window);

#ifdef __cplusplus
}
#endif // __cplusplus

#endif // WINIT_NATIVE_H
