package com.vipuljha.camphore.probe

import kotlinx.serialization.json.addJsonObject
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.put
import org.junit.Assert.assertEquals
import org.junit.Test

class VerdictTest {
    private fun outcomeAfter(outcome: Outcome, facing: String, outsideTheList: Boolean = false): Outcome {
        val data = buildJsonArray {
            addJsonObject {
                put("facing", facing)
                if (outsideTheList) put("outsideTheList", true)
                put("error", "No frame for 10 seconds")
            }
        }
        return Verdict(outcome, "", data).orErrorIfBroken().outcome
    }

    @Test
    fun aBrokenRearCameraLeavesAFailOpen() {
        assertEquals(Outcome.ERROR, outcomeAfter(Outcome.FAIL, "BACK"))
    }

    @Test
    fun aBrokenCameraDoesNotTakeBackAPass() {
        assertEquals(Outcome.PASS, outcomeAfter(Outcome.PASS, "BACK"))
    }

    @Test
    fun frontCamerasAndCamerasOutsideTheListDoNotCount() {
        assertEquals(Outcome.FAIL, outcomeAfter(Outcome.FAIL, "FRONT"))
        assertEquals(Outcome.FAIL, outcomeAfter(Outcome.FAIL, "BACK", outsideTheList = true))
    }
}
