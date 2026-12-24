plugins {
    id("com.android.application")
    kotlin("android")
    kotlin("plugin.compose")
    id("io.github.takahirom.roborazzi")
}

android {
    namespace = "app.almighty.game24"
    compileSdk = 36

    defaultConfig {
        applicationId = "app.almighty.game24"
        minSdk = 26
        targetSdk = 36
        versionCode = 30
        versionName = "1.0.14"
    }

    // Two builds of the same game. "direct" is the APK from GitHub Releases: it checks for new versions itself.
    // "play" is for Google Play: Play brings the updates, so it has no update check and no internet permission.
    flavorDimensions += "channel"
    productFlavors {
        create("direct") { dimension = "channel"; buildConfigField("boolean", "UPDATES", "true") }
        create("play") { dimension = "channel"; buildConfigField("boolean", "UPDATES", "false") }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures { compose = true; buildConfig = true }

    testOptions { unitTests { isIncludeAndroidResources = true } }

    // The game code and the text files are shared with the Windows app.
    sourceSets["main"].java.srcDir("../common/kotlin")
    sourceSets["main"].resources.srcDir("../common/resources")
}

// Only the release build of the Play flavour is needed (an app bundle). Tests and screenshots use "direct" debug.
androidComponents {
    beforeVariants(selector().withFlavor("channel" to "play")) { variant ->
        if (variant.buildType == "debug") variant.enable = false
    }
}

kotlin {
    compilerOptions { jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17) }
}

dependencies {
    implementation(project(":engine"))
    implementation(platform("androidx.compose:compose-bom:2025.06.01"))
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.foundation:foundation")
    implementation("androidx.activity:activity-compose:1.10.1")

    testImplementation(kotlin("test"))
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.robolectric:robolectric:4.18.1")
    testImplementation("io.github.takahirom.roborazzi:roborazzi:1.82.0")
    testImplementation("io.github.takahirom.roborazzi:roborazzi-compose:1.82.0")
    testImplementation("androidx.compose.ui:ui-test-junit4")
    debugImplementation("androidx.compose.ui:ui-test-manifest")
}

// Screenshot tests need the debug manifest of the Compose test library, so they run on debug only.
tasks.matching { it.name == "testReleaseUnitTest" }.configureEach { enabled = false }
