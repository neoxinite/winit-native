#ifndef WINIT_NATIVE_H
#define WINIT_NATIVE_H

#include <stdint.h>
#include <stdbool.h>


typedef struct winit_Window winit_Window;
typedef struct winit_EventLoop winit_EventLoop;
typedef struct winit_ActiveEventLoop winit_ActiveEventLoop;


typedef struct {
    const char* title;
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


typedef void (*winit_ResumedCallback)(
    const winit_ActiveEventLoop* event_loop, void* user_data
);

typedef void (*winit_WindowEventCallback)(
    const winit_ActiveEventLoop* event_loop, winit_WindowEvent window_event, void* user_data
);


typedef struct {
    void* user_data;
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


#ifdef __cplusplus
extern "C" {
#endif  // __cplusplus

winit_EventLoop* winit_EventLoop_new();
winit_Result winit_EventLoop_run(winit_EventLoop* event_loop, winit_WindowCallbacks callbacks);
winit_Result winit_EventLoop_exit(const winit_ActiveEventLoop* event_loop);
void winit_EventLoop_drop(winit_EventLoop* event_loop);

winit_Window* winit_Window_new(const winit_ActiveEventLoop* active_event_loop, winit_WindowAttributes window_attributes);
uint64_t winit_Window_id(const winit_Window* window);
void winit_Window_drop(winit_Window* window);

#ifdef __cplusplus
}
#endif  // __cplusplus


#endif  // WINIT_NATIVE_H
