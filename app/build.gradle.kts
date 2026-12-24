import org.gradle.process.ExecOperations
import javax.inject.Inject

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
}

android {
    namespace = "com.vipuljha.camphore"
    ndkVersion = "29.0.14206865"
    compileSdk {
        version = release(37)
    }

    defaultConfig {
        applicationId = "com.vipuljha.camphore"
        minSdk = 35
        targetSdk = 37
        versionCode = 1
        versionName = "1.0"

        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"

        ndk {
            abiFilters += "arm64-v8a"
        }
    }

    buildTypes {
        release {
            optimization {
                enable = true
                packageScope = setOf("androidx.**", "kotlin.**", "kotlinx.**")
            }
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_11
        targetCompatibility = JavaVersion.VERSION_11
    }
    buildFeatures {
        compose = true
    }
}

abstract class CargoNdkTask @Inject constructor(private val execOperations: ExecOperations) : DefaultTask() {
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val sources: ConfigurableFileCollection

    @get:Input
    abstract val release: Property<Boolean>

    @get:Input
    abstract val platform: Property<Int>

    @get:Internal
    abstract val workspaceDir: DirectoryProperty

    @get:Internal
    abstract val ndkDir: DirectoryProperty

    @get:Input
    abstract val ndkVersion: Property<String>

    @get:OutputDirectory
    abstract val outputDir: DirectoryProperty

    @TaskAction
    fun build() {
        execOperations.exec {
            workingDir = workspaceDir.get().asFile
            environment("ANDROID_NDK_HOME", ndkDir.get().asFile.path)
            commandLine(
                "cargo", "ndk",
                "--target", "arm64-v8a",
                "--platform", platform.get().toString(),
                "--output-dir", outputDir.get().asFile.path,
                "build", "--locked", "--package", "camphore-jni",
            )
            if (release.get()) args("--release")
        }
    }
}

androidComponents {
    onVariants { variant ->
        val cargoBuild = tasks.register<CargoNdkTask>("cargoBuild${variant.name.replaceFirstChar(Char::uppercase)}") {
            val root = rootProject.layout.projectDirectory
            sources.from(
                root.files(".cargo/config.toml", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml"),
                root.dir("core"),
                root.dir("kernels"),
            )
            release = variant.buildType != "debug"
            platform = variant.minSdk.apiLevel
            workspaceDir = root
            ndkDir = sdkComponents.ndkDirectory
            ndkVersion = android.ndkVersion
        }
        variant.sources.jniLibs?.addGeneratedSourceDirectory(cargoBuild, CargoNdkTask::outputDir)
    }
}

// app/gradle.lockfile lists the libraries that ship. The SBOM is made from it.
configurations.configureEach {
    if (name == "releaseRuntimeClasspath") resolutionStrategy.activateDependencyLocking()
}

dependencies {
    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.compose.material3)
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.graphics)
    implementation(libs.androidx.compose.ui.tooling.preview)
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.lifecycle.runtime.ktx)
    testImplementation(libs.junit)
    androidTestImplementation(platform(libs.androidx.compose.bom))
    androidTestImplementation(libs.androidx.compose.ui.test.junit4)
    androidTestImplementation(libs.androidx.espresso.core)
    androidTestImplementation(libs.androidx.junit)
    debugImplementation(libs.androidx.compose.ui.test.manifest)
    debugImplementation(libs.androidx.compose.ui.tooling)
}
