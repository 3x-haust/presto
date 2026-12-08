// swift-tools-version:5.9

import PackageDescription

let package = Package(
  name: "tauri-plugin-presto-device",
  platforms: [
    .iOS(.v17)
  ],
  products: [
    .library(
      name: "tauri-plugin-presto-device",
      type: .static,
      targets: ["tauri-plugin-presto-device"])
  ],
  dependencies: [
    .package(name: "Tauri", path: "../.tauri/tauri-api")
  ],
  targets: [
    .target(
      name: "tauri-plugin-presto-device",
      dependencies: [
        .byName(name: "Tauri")
      ],
      path: "Sources")
  ]
)
