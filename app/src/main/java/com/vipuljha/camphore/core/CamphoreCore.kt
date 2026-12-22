package com.vipuljha.camphore.core

/** Entry point to the Rust core in `core/camphore-jni`. */
object CamphoreCore {
    init {
        System.loadLibrary("camphore_jni")
    }

    external fun version(): String

    /** Runs a Halide kernel on a small test image and returns the sum of the output pixels. */
    external fun helloPipeline(): Long
}
