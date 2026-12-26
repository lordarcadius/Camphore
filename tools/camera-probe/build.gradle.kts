import org.gradle.process.ExecOperations
import javax.inject.Inject

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.serialization)
}

android {
    namespace = "com.vipuljha.camphore.probe"
    ndkVersion = "30.0.16248370"
    compileSdk {
        version = release(37)
    }

    defaultConfig {
        applicationId = "com.vipuljha.camphore.probe"
        minSdk = 35
        targetSdk = 37
        versionCode = 1
        versionName = "1.0"

        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"

        ndk {
            // x86_64 is for the emulator.
            abiFilters += listOf("arm64-v8a", "x86_64")
        }
        externalNativeBuild {
            ndkBuild {
                arguments += "NDK_APPLICATION_MK=src/main/cpp/Application.mk"
            }
        }
    }

    externalNativeBuild {
        ndkBuild {
            path = file("src/main/cpp/Android.mk")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_11
        targetCompatibility = JavaVersion.VERSION_11
    }
}

abstract class CompileShadersTask @Inject constructor(private val execOperations: ExecOperations) : DefaultTask() {
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.NAME_ONLY)
    abstract val shaders: ConfigurableFileCollection

    @get:Internal
    abstract val ndkDir: DirectoryProperty

    @get:Input
    abstract val ndkVersion: Property<String>

    @get:OutputDirectory
    abstract val outputDir: DirectoryProperty

    @TaskAction
    fun compile() {
        // The folder is named after the PC's system, and an NDK has only one.
        val tools = ndkDir.dir("shader-tools").get().asFile.listFiles().orEmpty().single { it.isDirectory }
        shaders.forEach { shader ->
            execOperations.exec {
                commandLine(
                    "$tools/glslc",
                    "--target-env=vulkan1.1",
                    shader.path,
                    "-o",
                    outputDir.file("${shader.name}.spv").get().asFile.path,
                )
            }
        }
    }
}

androidComponents {
    onVariants { variant ->
        val compileShaders = tasks.register<CompileShadersTask>("compile${variant.name.replaceFirstChar(Char::uppercase)}Spirv") {
            shaders.from(fileTree("src/main/shaders"))
            ndkDir = sdkComponents.ndkDirectory
            ndkVersion = android.ndkVersion
        }
        variant.sources.assets?.addGeneratedSourceDirectory(compileShaders, CompileShadersTask::outputDir)
    }
}

dependencies {
    implementation(project(":camera"))
    implementation(libs.kotlinx.serialization.json)
    testImplementation(libs.junit)
    androidTestImplementation(libs.androidx.espresso.core)
    androidTestImplementation(libs.androidx.junit)
}
