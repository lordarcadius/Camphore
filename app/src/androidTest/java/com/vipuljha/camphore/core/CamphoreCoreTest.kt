package com.vipuljha.camphore.core

import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class CamphoreCoreTest {
    @Test
    fun versionComesFromRust() {
        val version = CamphoreCore.version()
        assertTrue(version, Regex("""\d+\.\d+\.\d+""").matches(version))
    }

    @Test
    fun helloPipelineRunsAHalideKernel() {
        assertEquals(70_516L, CamphoreCore.helloPipeline())
    }
}
