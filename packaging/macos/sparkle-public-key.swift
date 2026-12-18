// Usage: swift packaging/macos/sparkle-public-key.swift <private-key-file>
//
// Prints the public key of Sparkle's EdDSA private key in the file, as the
// SUPublicEDKey of the app's Info.plist takes it: base64. The file holds the
// key as Sparkle's generate_keys -x exports it, the base64 of its 32-byte
// Ed25519 seed. The release derives the public key from the private key that
// signs the update, so that the two always match.
import CryptoKit
import Foundation

let arguments = CommandLine.arguments
guard arguments.count == 2 else {
    FileHandle.standardError.write("Usage: sparkle-public-key.swift <private-key-file>\n".data(using: .utf8)!)
    exit(2)
}
let privateKeyText = try String(contentsOfFile: arguments[1], encoding: .utf8)
    .trimmingCharacters(in: .whitespacesAndNewlines)
// Older versions of generate_keys exported a longer key, which this does not
// take: export it again with the generate_keys of scripts/sparkle-pin.sh.
guard let seed = Data(base64Encoded: privateKeyText), seed.count == 32 else {
    FileHandle.standardError.write(
        "sparkle-public-key: the file does not hold the base64 of a 32-byte Ed25519 seed\n".data(using: .utf8)!)
    exit(1)
}
let privateKey = try Curve25519.Signing.PrivateKey(rawRepresentation: seed)
print(privateKey.publicKey.rawRepresentation.base64EncodedString())
