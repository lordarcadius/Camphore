package com.vipuljha.camphore.probe

import com.vipuljha.camphore.camera.DeviceInfo
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.jsonObject

/**
 * Answers to the questions of PRD 5.1, with the numbers behind each answer.
 * [complete] is false while the tests still run, and stays false if the app dies.
 */
@Serializable
data class StreamTestReport(
    val schema: String = "camphore.stream-tests/1",
    val device: DeviceInfo,
    val complete: Boolean,
    val results: List<TestResult>,
) {
    fun toJson(): String = JSON.encodeToString(this)

    private companion object {
        val JSON = Json {
            encodeDefaults = true
            prettyPrint = true
        }
    }
}

@Serializable
data class TestResult(
    val id: String,
    val question: String,
    val outcome: Outcome,
    val reason: String,
    val data: JsonElement,
)

/**
 * From best to worst.
 * - `INCONCLUSIVE`: the test ran, but the scene or a short run does not allow an answer.
 * - `ERROR`: the test itself broke.
 */
@Serializable
enum class Outcome { PASS, INCONCLUSIVE, FAIL, ERROR }

/**
 * The best of several ways to do the same thing.
 * A FAIL next to an ERROR stays open, because the way that broke could have passed.
 */
fun Collection<Pair<Outcome, String>>.best(): Pair<Outcome, String> {
    val best = minBy { it.first }
    return if (best.first == Outcome.FAIL) maxBy { it.first } else best
}

data class Verdict(val outcome: Outcome, val reason: String, val data: JsonElement)

/**
 * A FAIL means that the phone said no. If a rear camera broke off instead, the answer is not known.
 * Cameras outside the phone's list do not count.
 */
fun Verdict.orErrorIfBroken(): Verdict {
    val broken = (data as? JsonArray).orEmpty().map { it.jsonObject }
        .any { "error" in it && "outsideTheList" !in it && it["facing"] == JsonPrimitive("BACK") }
    return if (outcome == Outcome.FAIL && broken) {
        copy(outcome = Outcome.ERROR, reason = "$reason A test broke, see the error in the data.")
    } else {
        this
    }
}
