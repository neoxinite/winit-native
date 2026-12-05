#ifndef WINIT_NATIVE_H
#define WINIT_NATIVE_H

#include <stdint.h>
#include <stdbool.h>

typedef struct {
    const char* title;
    uint32_t width;
    uint32_t height;
    bool resizable;
} winit_WindowAttributes;

typedef struct winit_Window winit_Window;
typedef struct winit_EventLoop winit_EventLoop;

#ifdef __cplusplus
extern "C" {
#endif  // __cplusplus

winit_EventLoop* winit_EventLoop_new();
void winit_EventLoop_drop(winit_EventLoop* event_loop);

winit_Window* winit_Window_new(winit_EventLoop* event_loop, winit_WindowAttributes window_attributes);
void winit_Window_drop(winit_Window* window);

#ifdef __cplusplus
}
#endif  // __cplusplus



#endif  // WINIT_NATIVE_H
