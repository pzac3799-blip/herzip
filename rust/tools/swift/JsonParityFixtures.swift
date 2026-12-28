#if canImport(Darwin)
import Darwin
#else
import Glibc
#endif
import Foundation

/// Generates authoritative JSON interoperability fixtures from the original
/// Swift `JSONValue` implementation.
///
/// Usage: JsonParityFixtures <cases.json> <output.json>
@main
struct JsonParityFixtures {
    static func main() {
        do {
            try run()
        } catch {
            let message = "JsonParityFixtures: \(error)\n"
            FileHandle.standardError.write(Data(message.utf8))
            exit(1)
        }
    }

    static func run() throws {
        let arguments = CommandLine.arguments
        guard arguments.count == 3 else {
            throw SkyfallError("usage: JsonParityFixtures <cases.json> <output.json>")
        }
        let manifestURL = URL(fileURLWithPath: arguments[1])
        let outputURL = URL(fileURLWithPath: arguments[2])
        let manifestText = try String(contentsOf: manifestURL, encoding: .utf8)
        let manifest = try JSON.parse(manifestText)
        guard let serializeCases = manifest.get("serialize")?.arrayValue,
            let parseCases = manifest.get("parse")?.arrayValue
        else {
            throw SkyfallError("manifest is missing serialize or parse cases")
        }

        var serializeOut: [JSONValue] = []
        var roundtripOut: [JSONValue] = []
        for item in serializeCases {
            guard let name = item.get("name")?.stringValue,
                let spec = item.get("value")
            else {
                throw SkyfallError("bad serialize case")
            }
            let value = try decode(spec)
            let variants: [(String, String)] = [
                ("compact", JSON.stringify(value)),
                ("compact_sorted", JSON.stringify(value, sortedKeys: true)),
                ("pretty", JSON.prettyString(value)),
                ("pretty_sorted", JSON.prettyString(value, sortedKeys: true)),
            ]
            var fields: [(String, JSONValue)] = [("name", .string(name))]
            for (variantName, text) in variants {
                fields.append((variantName, .string(text)))
            }
            serializeOut.append(.object(fields))

            var roundtripFields: [(String, JSONValue)] = [("name", .string(name))]
            for (variantName, text) in variants {
                let parsed = try JSON.parse(text)
                roundtripFields.append(
                    ("from_\(variantName)", .string(JSON.stringify(parsed)))
                )
            }
            roundtripOut.append(.object(roundtripFields))
        }

        var parseOut: [JSONValue] = []
        for item in parseCases {
            guard let name = item.get("name")?.stringValue,
                let input = item.get("input")?.stringValue
            else {
                throw SkyfallError("bad parse case")
            }
            do {
                let value = try JSON.parse(input)
                parseOut.append(
                    .object([
                        ("name", .string(name)),
                        ("ok", .bool(true)),
                        ("compact", .string(JSON.stringify(value))),
                    ]))
            } catch {
                parseOut.append(
                    .object([
                        ("name", .string(name)),
                        ("ok", .bool(false)),
                        ("error", .string(String(describing: error))),
                    ]))
            }
        }

        let document: JSONValue = .object([
            ("schema", .int(1)),
            ("source", .string("swift/Sources/SkyfallCore/JSON.swift")),
            ("serialize", .array(serializeOut)),
            ("roundtrip", .array(roundtripOut)),
            ("parse", .array(parseOut)),
        ])
        let text = JSON.prettyString(document, sortedKeys: true) + "\n"
        try text.write(to: outputURL, atomically: true, encoding: .utf8)
    }

    static func decode(_ spec: JSONValue) throws -> JSONValue {
        guard let type = spec.get("t")?.stringValue else {
            throw SkyfallError("value spec without t")
        }
        switch type {
        case "string":
            guard let text = spec.get("v")?.stringValue else {
                throw SkyfallError("string spec without v")
            }
            return .string(text)
        case "int":
            guard let text = spec.get("v")?.stringValue, let value = Int(text) else {
                throw SkyfallError("bad int spec")
            }
            return .int(value)
        case "number":
            if let bitsText = spec.get("bits")?.stringValue {
                guard let bits = UInt64(bitsText, radix: 16) else {
                    throw SkyfallError("bad number bits \(bitsText)")
                }
                return .number(Double(bitPattern: bits))
            }
            guard let text = spec.get("v")?.stringValue, let value = Double(text) else {
                throw SkyfallError("bad number spec")
            }
            return .number(value)
        case "bool":
            guard let flag = spec.get("v")?.boolValue else {
                throw SkyfallError("bool spec without v")
            }
            return .bool(flag)
        case "null":
            return .null
        case "array":
            guard let items = spec.get("v")?.arrayValue else {
                throw SkyfallError("array spec without v")
            }
            return .array(try items.map { try Self.decode($0) })
        case "object":
            guard let entries = spec.get("v")?.arrayValue else {
                throw SkyfallError("object spec without v")
            }
            var members: [(String, JSONValue)] = []
            for entry in entries {
                guard let pair = entry.arrayValue, pair.count == 2,
                    let key = pair[0].stringValue
                else {
                    throw SkyfallError("bad object entry")
                }
                members.append((key, try Self.decode(pair[1])))
            }
            return .object(members)
        default:
            throw SkyfallError("unknown value spec type \(type)")
        }
    }
}
