LOCAL_PATH := $(call my-dir)

include $(CLEAR_VARS)
LOCAL_MODULE := vulkan_import
LOCAL_SRC_FILES := vulkan_import.cpp
LOCAL_CFLAGS := -Wall -Wextra -Werror -Wno-missing-field-initializers -Wno-missing-designated-field-initializers
LOCAL_LDLIBS := -lvulkan -landroid
include $(BUILD_SHARED_LIBRARY)
