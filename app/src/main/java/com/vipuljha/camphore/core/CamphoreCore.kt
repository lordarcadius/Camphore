package com.vipuljha.camphore.core

/** Entry point to the Rust core in `core/camphore-jni`. */
object CamphoreCore {
    init {
        System.loadLibrary("camphore_jni")
    }

    external fun version(): String

    external fun kernelsAbiVersion(): Int
}
