// swift-tools-version: 5.9
import Foundation
import PackageDescription

let packageDir = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
let repoRoot = packageDir.deletingLastPathComponent().deletingLastPathComponent()
let releaseLib = repoRoot.appendingPathComponent("target/release/libsrx_mobile.a").path
let debugLib = repoRoot.appendingPathComponent("target/debug/libsrx_mobile.a").path
let fm = FileManager.default

let rustLinkerSettings: [LinkerSetting] = {
    var settings: [LinkerSetting] = [
        .linkedFramework("Security"),
    ]
    if fm.fileExists(atPath: releaseLib) {
        settings.append(.unsafeFlags([releaseLib]))
    } else if fm.fileExists(atPath: debugLib) {
        settings.append(.unsafeFlags([debugLib]))
    }
    return settings
}()

let package = Package(
    name: "SharbhMobile",
    platforms: [
        .iOS(.v17),
        .macOS(.v14),
    ],
    products: [
        .library(name: "SrxMobileKit", targets: ["SrxMobileKit"]),
        .library(name: "SrxMobileUI", targets: ["SrxMobileUI"]),
        .library(name: "SrxNotificationService", targets: ["SrxNotificationService"]),
    ],
    targets: [
        .target(
            name: "CSrxMobile",
            path: "Sources/CSrxMobile",
            publicHeadersPath: "include"
        ),
        .target(
            name: "SrxMobileKit",
            dependencies: ["CSrxMobile"],
            path: "Sources/SrxMobileKit",
            linkerSettings: rustLinkerSettings
        ),
        .target(
            name: "SrxMobileUI",
            dependencies: ["SrxMobileKit"],
            path: "Sources/SrxMobileUI",
            linkerSettings: [
                .linkedFramework("PDFKit"),
                .linkedFramework("AVKit"),
                .linkedFramework("AVFoundation"),
                .linkedFramework("ImageIO"),
            ]
        ),
        .target(
            name: "SrxNotificationService",
            dependencies: ["SrxMobileKit"],
            path: "Sources/SrxNotificationService"
        ),
        .testTarget(
            name: "SrxMobileKitTests",
            dependencies: ["SrxMobileKit", "SrxNotificationService"],
            path: "Tests/SrxMobileKitTests",
            linkerSettings: rustLinkerSettings
        ),
    ]
)
