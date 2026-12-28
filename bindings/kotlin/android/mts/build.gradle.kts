plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.android")
    `maven-publish`
}

android {
    namespace = "com.mts"
    compileSdk = 34

    defaultConfig {
        minSdk = 24
    }

    // Java and Kotlin have to target the same JVM version
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
    }

    sourceSets {
        getByName("main") {
            jniLibs.srcDirs("src/main/jniLibs")
            kotlin.srcDirs("src/main/kotlin", "generated/uniffi/kotlin")
        }
    }

    publishing {
        singleVariant("release")
    }
}

dependencies {
    implementation("net.java.dev.jna:jna:5.14.0@aar")
}

afterEvaluate {
    publishing {
        publications {
            register<MavenPublication>("release") {
                groupId = "com.mts"
                artifactId = "mts"
                version = "0.1.0"
                from(components["release"])
            }
        }
    }
}
