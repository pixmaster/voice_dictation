import com.android.build.api.artifact.SingleArtifact
import groovy.json.JsonSlurper
import java.util.Properties
import javax.inject.Inject
import org.gradle.process.ExecOperations

plugins { id("com.android.application") version "9.2.0" }

val minApi = 31

/** One version for all platforms, in package.json. scripts/bump-version.mjs raises it on every commit. */
val appVersion = providers.fileContents(rootProject.layout.projectDirectory.file("../package.json")).asText
    .map { (JsonSlurper().parseText(it) as Map<*, *>)["version"] as String }.get()

/** This computer only, not in git: the SDK path and the passwords of the signing key. */
val localProperties = Properties().apply {
    providers.fileContents(rootProject.layout.projectDirectory.file("local.properties")).asText.orNull?.let { load(it.reader()) }
}

android {
    namespace = "io.github.pixmaster.voicedictation"
    compileSdk = 36
    ndkVersion = "30.0.16248370"
    defaultConfig {
        applicationId = "io.github.pixmaster.voicedictation"
        minSdk = minApi
        targetSdk = 36
        // Android refuses to install a lower code over a higher one.
        versionCode = appVersion.split(".").map(String::toInt).let { (major, minor, patch) -> major * 1_000_000 + minor * 1_000 + patch }
        versionName = appVersion
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    signingConfigs {
        create("release") {
            storeFile = file("release-key.p12")
            // null, not "": then the build stops and names the missing property.
            storePassword = localProperties.getProperty("release.store.password").orEmpty().ifEmpty { null }
            keyAlias = "voice_dictation"
            keyPassword = localProperties.getProperty("release.key.password").orEmpty().ifEmpty { storePassword }
        }
    }
    buildTypes {
        release { signingConfig = signingConfigs.getByName("release") }
    }
}

/** Builds crates/stt-android for each architecture. Only the NDK linker is needed, since all the code is Rust. */
abstract class CargoBuild @Inject constructor(private val exec: ExecOperations) : DefaultTask() {
    /** Android folder name -> Rust target. */
    @get:Input abstract val targets: MapProperty<String, String>
    @get:Input abstract val minApi: Property<Int>
    @get:Internal abstract val ndk: DirectoryProperty
    @get:Internal abstract val workspace: DirectoryProperty
    @get:OutputDirectory abstract val out: DirectoryProperty

    // cargo decides what has changed: it knows the dependencies, and running it again costs almost nothing.
    init { outputs.upToDateWhen { false } }

    @TaskAction
    fun build() {
        val windows = System.getProperty("os.name").startsWith("Windows")
        val exe = if (windows) ".exe" else ""
        val host = ndk.get().asFile.resolve("toolchains/llvm/prebuilt").listFiles()!!.single()
        // Android Studio does not see the PATH from the terminal, so try the usual rustup location first.
        val cargo = File(System.getProperty("user.home"), ".cargo/bin/cargo$exe").takeIf { it.exists() }?.path ?: "cargo"
        for ((abi, target) in targets.get()) {
            val env = "CARGO_TARGET_${target.uppercase().replace('-', '_')}"
            exec.exec {
                workingDir = workspace.get().asFile
                environment("${env}_LINKER", host.resolve("bin/clang$exe").path)
                environment("${env}_RUSTFLAGS", "-Clink-arg=--target=$target${minApi.get()}")
                commandLine(cargo, "build", "--release", "-p", "stt-android", "--target", target)
            }
            workspace.get().asFile.resolve("target/$target/release/libstt_android.so")
                .copyTo(out.get().asFile.resolve("$abi/libstt_android.so"), overwrite = true)
        }
    }
}

/** Puts the licenses into the assets of the APK: whoever gets the APK has to get them too. */
abstract class CopyLicenses : DefaultTask() {
    @get:InputFiles abstract val files: ConfigurableFileCollection
    @get:OutputDirectory abstract val out: DirectoryProperty

    @TaskAction
    fun copy() = files.forEach { it.copyTo(out.get().asFile.resolve(it.name), overwrite = true) }
}

androidComponents {
    onVariants { variant ->
        val name = variant.name.replaceFirstChar(Char::uppercase)
        val licenses = tasks.register<CopyLicenses>("copy${name}Licenses") {
            files.from(listOf("LICENSE", "THIRD-PARTY-LICENSES.txt").map { rootProject.layout.projectDirectory.file("../$it") })
        }
        variant.sources.assets?.addGeneratedSourceDirectory(licenses, CopyLicenses::out)
        val task = tasks.register<CargoBuild>("cargo$name") {
            // Only the emulator needs x86_64; each architecture adds about 72 MB of models to the APK.
            targets.put("arm64-v8a", "aarch64-linux-android")
            if (variant.debuggable) targets.put("x86_64", "x86_64-linux-android")
            minApi = project.extensions.getByType<com.android.build.api.dsl.ApplicationExtension>().defaultConfig.minSdk
            ndk = sdkComponents.ndkDirectory
            workspace = rootProject.layout.projectDirectory.dir("..")
        }
        variant.sources.jniLibs?.addGeneratedSourceDirectory(task, CargoBuild::out)

        // The builds for all platforms are collected in release/ at the root of the repository. The debug APK is only for
        // the emulator and for testing, so it stays in app/build.
        if (variant.debuggable) return@onVariants
        val copyApk = tasks.register<Copy>("copy${name}Apk") {
            from(variant.artifacts.get(SingleArtifact.APK)) { include("*.apk") }
            into(rootProject.layout.projectDirectory.dir("../release"))
            rename("app-release\\.apk", "voice-dictation-android_v$appVersion.apk")
        }
        tasks.matching { it.name == "assemble$name" }.configureEach { dependsOn(copyApk) }
    }
}
