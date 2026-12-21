import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    kotlin("jvm")
}

java {
    sourceCompatibility = JavaVersion.VERSION_17
    targetCompatibility = JavaVersion.VERSION_17
}

kotlin {
    compilerOptions { jvmTarget = JvmTarget.JVM_17 }
}

dependencies {
    testImplementation(kotlin("test"))
}

tasks.test {
    useJUnitPlatform()
}


tasks.register<JavaExec>("exportPack") {
    classpath = sourceSets["test"].runtimeClasspath
    mainClass.set("app.almighty.game24.engine.ExportKt")
    jvmArgs("-Dfile.encoding=UTF-8", "-Dstdout.encoding=UTF-8")
    standardOutput = file("build/export.json").outputStream()
}

tasks.register<JavaExec>("exportVectors") {
    classpath = sourceSets["test"].runtimeClasspath
    mainClass.set("app.almighty.game24.engine.VectorsKt")
    jvmArgs("-Dfile.encoding=UTF-8", "-Dstdout.encoding=UTF-8")
    standardOutput = file("build/vectors.json").outputStream()
}
