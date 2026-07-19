plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "com.wms.pda.printAgent"
    compileSdk = 34

    defaultConfig {
        applicationId = "com.wms.pda.printAgent"
        minSdk = 26
        targetSdk = 34
        versionCode = 1
        versionName = "1.0"

        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    buildTypes {
        release {
            isMinifyEnabled = false  // Temporarily disable minification
            isShrinkResources = false
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_11
        targetCompatibility = JavaVersion.VERSION_11
    }

    kotlinOptions {
        jvmTarget = "11"
    }

    testOptions {
        unitTests {
            isIncludeAndroidResources = true
        }
    }

    sourceSets {
        getByName("main") {
            jniLibs.srcDirs("src/main/jniLibs")
        }
    }

    // Disable automatic packaging of native libraries if we're managing them manually
    packaging {
        jniLibs {
            useLegacyPackaging = false
        }
    }
}

// Rust build integration tasks
tasks.register<Exec>("buildRustAarch64") {
    group = "rust"
    description = "Build Rust agent for aarch64-linux-android"
    workingDir = file("../rust-agent")
    
    if (System.getProperty("os.name").lowercase().contains("windows")) {
        commandLine("cargo", "build", "--target", "aarch64-linux-android", "--release")
    } else {
        commandLine("cargo", "build", "--target", "aarch64-linux-android", "--release")
    }
}

tasks.register<Exec>("buildRustArmv7") {
    group = "rust"
    description = "Build Rust agent for armv7-linux-androideabi"
    workingDir = file("../rust-agent")
    
    if (System.getProperty("os.name").lowercase().contains("windows")) {
        commandLine("cargo", "build", "--target", "armv7-linux-androideabi", "--release")
    } else {
        commandLine("cargo", "build", "--target", "armv7-linux-androideabi", "--release")
    }
}

tasks.register("buildRustAll") {
    group = "rust"
    description = "Build Rust agent for all Android architectures"
    dependsOn("buildRustAarch64", "buildRustArmv7")
}

tasks.register<Copy>("copyRustLibs") {
    group = "rust"
    description = "Copy Rust .so files to jniLibs directory"
    dependsOn("buildRustAll")
    
    from("../rust-agent/target/aarch64-linux-android/release") {
        include("librust_agent.so")
        into("arm64-v8a")
    }
    from("../rust-agent/target/armv7-linux-androideabi/release") {
        include("librust_agent.so")
        into("armeabi-v7a")
    }
    
    into("src/main/jniLibs")
}

// Hook into the build process
tasks.named("preBuild") {
    dependsOn("copyRustLibs")
}

dependencies {
    implementation("androidx.core:core-ktx:1.12.0")
    implementation("androidx.appcompat:appcompat:1.6.1")
    implementation("com.google.android.material:material:1.11.0")
    implementation("androidx.constraintlayout:constraintlayout:2.1.4")

    testImplementation("junit:junit:4.13.2")
    testImplementation("org.mockito:mockito-core:5.8.0")
    testImplementation("org.mockito.kotlin:mockito-kotlin:5.2.1")
    testImplementation("org.robolectric:robolectric:4.11.1")
    testImplementation("androidx.test:core-ktx:1.5.0")
    testImplementation("org.jetbrains.kotlin:kotlin-test:1.9.20")
    androidTestImplementation("androidx.test.ext:junit:1.1.5")
    androidTestImplementation("androidx.test.espresso:espresso-core:3.5.1")
    androidTestImplementation("androidx.test.uiautomator:uiautomator:2.3.0")
    androidTestImplementation("androidx.test:rules:1.5.0")
    androidTestImplementation("androidx.test:runner:1.5.2")
}
