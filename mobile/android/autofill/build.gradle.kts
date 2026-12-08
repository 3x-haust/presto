plugins {
    id("com.android.library")
}

val builtInKotlin = providers.gradleProperty("android.builtInKotlin").orNull != "false"
if (!builtInKotlin) apply(plugin = "org.jetbrains.kotlin.android")

android {
    namespace = "dev.presto.autofill"
    compileSdk = 37

    defaultConfig {
        minSdk = 26
        consumerProguardFiles("consumer-rules.pro")
    }

    if (builtInKotlin) {
        sourceSets["main"].kotlin.directories.add("src/generated/kotlin")
    } else {
        sourceSets["main"].java.srcDir("src/generated/kotlin")
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    testOptions.unitTests.isReturnDefaultValues = true
    testOptions.unitTests.all {
        for (name in listOf("PRESTO_TEST_VAULT", "PRESTO_TEST_SECRET", "PRESTO_TEST_PASSWORD")) {
            it.environment(name, System.getenv(name) ?: "")
        }
    }
}

dependencies {
    implementation("net.java.dev.jna:jna:5.19.1@aar")
    implementation("androidx.core:core-ktx:1.19.1")
    implementation("androidx.appcompat:appcompat:1.7.1")
    implementation("com.google.android.material:material:1.13.0")
    implementation("androidx.biometric:biometric:1.1.0")
    implementation("androidx.autofill:autofill:1.3.0")
    implementation("androidx.credentials:credentials:1.6.0")

    testImplementation("junit:junit:4.13.2")
    testImplementation("net.java.dev.jna:jna:5.19.1")
    testImplementation("org.json:json:20250517")
}
