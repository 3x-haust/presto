plugins {
    id("com.android.application")
}

android {
    namespace = "dev.presto.testapp"
    compileSdk = 37

    defaultConfig {
        applicationId = "dev.presto.testapp"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0"
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    implementation(project(":autofill"))
    implementation("androidx.appcompat:appcompat:1.7.1")
    implementation("com.google.android.material:material:1.13.0")
    implementation("androidx.credentials:credentials:1.6.0")
}
