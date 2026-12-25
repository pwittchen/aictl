// C ABI over Apple's FoundationModels framework (Apple Intelligence).
// Built by `build.rs`, called from `llm/apple/ffi.rs`.

import Foundation
import FoundationModels

/// `(context, kind, text, input tokens, output tokens)`.
/// `text` is only valid for the duration of the call.
public typealias EventCallback =
    @convention(c) (UnsafeMutableRawPointer, Int32, UnsafePointer<CChar>, Int64, Int64) -> Void

private enum EventKind {
    static let delta: Int32 = 0
    static let done: Int32 = 1
    static let failed: Int32 = 2
    static let contextExceeded: Int32 = 3
}

private struct Turn: Decodable {
    let role: String
    let content: String
}

private struct Request: Decodable {
    let instructions: String
    let history: [Turn]
    let prompt: String
    let maxTokens: Int
    let temperature: Double
}

private final class TaskHandle {
    let task: Task<Void, Never>
    init(_ task: Task<Void, Never>) { self.task = task }
}

private struct Sink: @unchecked Sendable {
    let context: UnsafeMutableRawPointer
    let callback: EventCallback

    func send(_ kind: Int32, _ text: String, input: Int = -1, output: Int = -1) {
        text.withCString { callback(context, kind, $0, Int64(input), Int64(output)) }
    }
}

/// Must stay in sync with `Availability::from_code` in `apple.rs`.
@_cdecl("aictl_apple_availability")
public func aictlAppleAvailability() -> Int32 {
    guard #available(macOS 26.0, *) else { return 1 }
    switch SystemLanguageModel.default.availability {
    case .available: return 0
    case .unavailable(.deviceNotEligible): return 2
    case .unavailable(.appleIntelligenceNotEnabled): return 3
    case .unavailable(.modelNotReady): return 4
    case .unavailable: return 5
    }
}

@_cdecl("aictl_apple_context_size")
public func aictlAppleContextSize() -> Int64 {
    guard #available(macOS 26.0, *) else { return 0 }
    return Int64(SystemLanguageModel.default.contextSize)
}

/// Starts a generation. `callback` receives any number of deltas followed by
/// exactly one terminal event, after which `context` is never touched again.
/// The returned handle must be passed to `aictl_apple_release`.
@_cdecl("aictl_apple_generate")
public func aictlAppleGenerate(
    _ json: UnsafePointer<CChar>,
    _ context: UnsafeMutableRawPointer,
    _ callback: @escaping EventCallback
) -> UnsafeMutableRawPointer {
    let body = String(cString: json)
    let sink = Sink(context: context, callback: callback)
    let task = Task.detached {
        guard #available(macOS 26.0, *) else {
            sink.send(EventKind.failed, "macOS 26 or newer is required")
            return
        }
        await generate(body, sink)
    }
    return Unmanaged.passRetained(TaskHandle(task)).toOpaque()
}

/// Cancels the generation if it is still running and frees the handle.
@_cdecl("aictl_apple_release")
public func aictlAppleRelease(_ handle: UnsafeMutableRawPointer) {
    Unmanaged<TaskHandle>.fromOpaque(handle).takeRetainedValue().task.cancel()
}

@available(macOS 26.0, *)
private func generate(_ body: String, _ sink: Sink) async {
    do {
        let request = try JSONDecoder().decode(Request.self, from: Data(body.utf8))
        var entries: [Transcript.Entry] = [
            .instructions(
                .init(segments: [text(request.instructions)], toolDefinitions: []))
        ]
        for turn in request.history {
            if turn.role == "assistant" {
                entries.append(.response(.init(assetIDs: [], segments: [text(turn.content)])))
            } else {
                entries.append(.prompt(.init(segments: [text(turn.content)])))
            }
        }
        // The user already chose what to work on; the default guardrails
        // reject plenty of ordinary source code and logs.
        let model = SystemLanguageModel(guardrails: .permissiveContentTransformations)
        let session = LanguageModelSession(model: model, transcript: Transcript(entries: entries))
        let options = GenerationOptions(
            temperature: request.temperature, maximumResponseTokens: request.maxTokens)

        // Snapshots are cumulative; forward only the new suffix.
        var full = ""
        for try await snapshot in session.streamResponse(to: request.prompt, options: options) {
            let next = snapshot.content
            if next.utf8.count > full.utf8.count, next.utf8.starts(with: full.utf8) {
                sink.send(EventKind.delta, String(next.utf8.dropFirst(full.utf8.count)) ?? "")
            }
            full = next
        }
        try Task.checkCancellation()

        // Token counts exist from macOS 27 on; the Rust side estimates otherwise.
        #if compiler(>=6.4)
        if #available(macOS 27.0, *) {
            let usage = session.usage
            sink.send(
                EventKind.done, full,
                input: usage.input.totalTokenCount, output: usage.output.totalTokenCount)
            return
        }
        #endif
        sink.send(EventKind.done, full)
    } catch {
        sink.send(
            isContextExceeded(error) ? EventKind.contextExceeded : EventKind.failed,
            error.localizedDescription)
    }
}

@available(macOS 26.0, *)
private func text(_ content: String) -> Transcript.Segment {
    .text(.init(content: content))
}

@available(macOS 26.0, *)
private func isContextExceeded(_ error: Error) -> Bool {
    #if compiler(>=6.4)
    if #available(macOS 27.0, *), case LanguageModelError.contextSizeExceeded = error {
        return true
    }
    #endif
    if case LanguageModelSession.GenerationError.exceededContextWindowSize = error {
        return true
    }
    return false
}
