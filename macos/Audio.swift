import AVFoundation
import Dispatch
import Foundation
import Speech
import os

typealias RecognitionEvent = @convention(c) (UInt64, UnsafePointer<CChar>?, Bool, Bool) -> Void
typealias AudioLocaleCallback = @convention(c) (UnsafeMutableRawPointer, UnsafePointer<CChar>) -> Void

@MainActor
private final class AudioCapture {
    static var current: AudioCapture?
    let recognizer: SFSpeechRecognizer
    let engine: AVAudioEngine
    let feed: OSAllocatedUnfairLock<SFSpeechAudioBufferRecognitionRequest?>
    let task: SFSpeechRecognitionTask
    var capturing = true

    init(recognizer: SFSpeechRecognizer, engine: AVAudioEngine,
         feed: OSAllocatedUnfairLock<SFSpeechAudioBufferRecognitionRequest?>,
         task: SFSpeechRecognitionTask) {
        self.recognizer = recognizer
        self.engine = engine
        self.feed = feed
        self.task = task
    }

    func detachInput() -> SFSpeechAudioBufferRecognitionRequest? {
        if capturing {
            capturing = false
            engine.stop()
            engine.inputNode.removeTap(onBus: 0)
        }
        return feed.withLockUnchecked { request in
            defer { request = nil }
            return request
        }
    }
}

@_cdecl("pp_mac_audio_permission")
func ppMacAudioPermission(_ kind: UInt8) -> UInt8 {
    if kind == 0 {
        switch AVCaptureDevice.authorizationStatus(for: .audio) {
        case .notDetermined: return 0
        case .authorized: return 1
        default: return 2
        }
    }
    switch SFSpeechRecognizer.authorizationStatus() {
    case .notDetermined: return 0
    case .authorized: return 1
    default: return 2
    }
}

@_cdecl("pp_mac_audio_request_permission")
func ppMacAudioRequestPermission(_ kind: UInt8, _ done: @escaping @convention(c) (UInt8, Bool) -> Void) {
    if kind == 0 {
        AVCaptureDevice.requestAccess(for: .audio) { granted in
            DispatchQueue.main.async { done(kind, granted) }
        }
    } else {
        SFSpeechRecognizer.requestAuthorization { status in
            let granted = status == .authorized
            DispatchQueue.main.async { done(kind, granted) }
        }
    }
}

@_cdecl("pp_mac_audio_locales")
func ppMacAudioLocales(_ context: UnsafeMutableRawPointer, _ emit: AudioLocaleCallback) {
    for locale in SFSpeechRecognizer.supportedLocales() {
        locale.identifier.withCString { emit(context, $0) }
    }
}

@MainActor
@_cdecl("pp_mac_audio_start")
func ppMacAudioStart(_ id: UInt64, _ identifier: UnsafePointer<CChar>,
                             _ event: @escaping RecognitionEvent) -> UInt8 {
    let locale = Locale(identifier: String(cString: identifier))
    // Speech may substitute the keyboard dictation language.
    guard let recognizer = SFSpeechRecognizer(locale: locale),
        recognizer.locale.language.isEquivalent(to: locale.language),
        recognizer.supportsOnDeviceRecognition
    else { return 1 }
    guard recognizer.isAvailable else { return 2 }

    let engine = AVAudioEngine()
    let input = engine.inputNode
    let format = input.outputFormat(forBus: 0)
    guard format.sampleRate > 0, format.channelCount > 0 else { return 3 }

    let request = SFSpeechAudioBufferRecognitionRequest()
    request.requiresOnDeviceRecognition = true
    request.shouldReportPartialResults = false
    request.taskHint = .dictation

    // The native tap never calls Rust and cannot append after the request is detached.
    let feed = OSAllocatedUnfairLock(uncheckedState: Optional(request))
    let bufferSize = AVAudioFrameCount((format.sampleRate / 10).rounded(.up))
    do {
        try input.installAudioTap(onBus: 0, bufferSize: bufferSize, format: format) { buffer, _ in
            feed.withLockUnchecked { $0?.append(AVAudioPCMBuffer(copying: buffer)) }
        }
    } catch {
        return 4
    }

    let task = recognizer.recognitionTask(with: request) { @Sendable result, error in
        let transcript = result?.bestTranscription.formattedString
        let finalResult = result?.isFinal == true
        let failed = error != nil
        DispatchQueue.main.async {
            if let transcript {
                transcript.withCString { event(id, $0, finalResult, failed) }
            } else {
                event(id, nil, finalResult, failed)
            }
        }
    }
    AudioCapture.current = AudioCapture(recognizer: recognizer, engine: engine, feed: feed, task: task)
    engine.prepare()
    do {
        try engine.start()
        return 0
    } catch {
        ppMacAudioCancel()
        return 4
    }
}

@MainActor
@_cdecl("pp_mac_audio_finish")
func ppMacAudioFinish() {
    guard let capture = AudioCapture.current else { return }
    capture.detachInput()?.endAudio()
    capture.task.finish()
}

@MainActor
@_cdecl("pp_mac_audio_cancel")
func ppMacAudioCancel() {
    guard let capture = AudioCapture.current else { return }
    AudioCapture.current = nil
    _ = capture.detachInput()
    capture.task.cancel()
}
