import AVFoundation
import Foundation
import Speech
import os

/// Records one utterance and emits its final transcript on the main actor.
@MainActor
final class Voice {
    private enum VoiceError: LocalizedError {
        case microphonePermission
        case speechPermission
        case unsupportedLocale(String)
        case recognizerUnavailable(String)
        case noAudioInput
        case stoppedBeforeRecording
        case noSpeech
        case finalizationTimedOut

        var errorDescription: String? {
            switch self {
            case .microphonePermission:
                return "请在「系统设置 › 隐私与安全性 › 麦克风」中允许 PP 使用麦克风。"
            case .speechPermission:
                return "请在「系统设置 › 隐私与安全性 › 语音识别」中允许 PP 使用语音识别。"
            case .unsupportedLocale(let locale):
                return "此 Mac 无法对 \(locale) 进行本地听写。"
            case .recognizerUnavailable(let locale):
                return "\(locale) 的本地听写当前不可用。"
            case .noAudioInput:
                return "找不到可用的麦克风，请检查系统的声音输入设置。"
            case .stoppedBeforeRecording:
                return "听写在麦克风开始录音前已停止。"
            case .noSpeech:
                return "没有识别到语音。"
            case .finalizationTimedOut:
                return "等待本地听写结果超时，请重试。"
            }
        }
    }

    @MainActor
    private final class Session {
        enum Phase {
            case authorizing
            case recording
            case finishing
        }

        let id = UUID()
        let partial: (String) -> Void
        let done: (Result<String, Error>) -> Void
        var phase = Phase.authorizing
        var recognizer: SFSpeechRecognizer?
        var engine: AVAudioEngine?
        var audioFeed: OSAllocatedUnfairLock<SFSpeechAudioBufferRecognitionRequest?>?
        var recognitionTask: SFSpeechRecognitionTask?
        var timeout: Task<Void, Never>?

        init(partial: @escaping (String) -> Void, done: @escaping (Result<String, Error>) -> Void) {
            self.partial = partial
            self.done = done
        }

        func stopCapturing() {
            engine?.stop()
            engine?.inputNode.removeTap(onBus: 0)
            engine = nil
        }

        func tearDown() {
            timeout?.cancel()
            stopCapturing()
            audioFeed?.withLockUnchecked { $0 = nil }
            recognitionTask?.cancel()
        }
    }

    private var session: Session?

    isolated deinit {
        cancel()
    }

    static var authorized: Bool {
        AVCaptureDevice.authorizationStatus(for: .audio) == .authorized
            && SFSpeechRecognizer.authorizationStatus() == .authorized
    }

    static func authorize() async throws {
        if AVCaptureDevice.authorizationStatus(for: .audio) == .notDetermined {
            _ = await AVCaptureDevice.requestAccess(for: .audio)
        }
        guard AVCaptureDevice.authorizationStatus(for: .audio) == .authorized else {
            throw VoiceError.microphonePermission
        }
        if SFSpeechRecognizer.authorizationStatus() == .notDetermined {
            _ = await withCheckedContinuation { continuation in
                SFSpeechRecognizer.requestAuthorization { @Sendable status in
                    continuation.resume(returning: status)
                }
            }
        }
        guard authorized else { throw VoiceError.speechPermission }
    }

    func start(
        locale: String,
        partial: @escaping (String) -> Void,
        done: @escaping (Result<String, Error>) -> Void
    ) {
        cancel()
        let session = Session(partial: partial, done: done)
        self.session = session
        let id = session.id

        Task { [weak self] in
            guard self?.session?.id == id else { return }
            guard AVCaptureDevice.authorizationStatus(for: .audio) == .authorized else {
                self?.complete(id, with: .failure(VoiceError.microphonePermission))
                return
            }
            guard let self, let current = self.session, current.id == id else { return }
            guard SFSpeechRecognizer.authorizationStatus() == .authorized else {
                self.complete(id, with: .failure(VoiceError.speechPermission))
                return
            }
            do {
                try self.record(locale: locale, session: current)
            } catch {
                self.complete(id, with: .failure(error))
            }
        }
    }

    func stop() {
        guard let session else { return }
        switch session.phase {
        case .authorizing:
            complete(session.id, with: .failure(VoiceError.stoppedBeforeRecording))
        case .recording:
            session.phase = .finishing
            session.stopCapturing()
            let request = session.audioFeed?.withLockUnchecked { activeRequest in
                let request = activeRequest
                activeRequest = nil
                return request
            }
            request?.endAudio()
            session.recognitionTask?.finish()
            session.timeout?.cancel()
            let id = session.id
            session.timeout = Task { [weak self] in
                try? await Task.sleep(for: .seconds(5))
                guard !Task.isCancelled else { return }
                self?.complete(id, with: .failure(VoiceError.finalizationTimedOut))
            }
        case .finishing:
            break
        }
    }

    func cancel() {
        let current = session
        session = nil
        current?.tearDown()
    }

    private func record(locale: String, session: Session) throws {
        let requestedLocale = Locale(identifier: locale)
        // The initializer may substitute the keyboard dictation language.
        guard let recognizer = SFSpeechRecognizer(locale: requestedLocale),
            recognizer.locale.language.isEquivalent(to: requestedLocale.language),
            recognizer.supportsOnDeviceRecognition
        else {
            throw VoiceError.unsupportedLocale(locale)
        }
        guard recognizer.isAvailable else {
            throw VoiceError.recognizerUnavailable(locale)
        }

        let engine = AVAudioEngine()
        let input = engine.inputNode
        let format = input.outputFormat(forBus: 0)
        guard format.sampleRate > 0, format.channelCount > 0 else {
            throw VoiceError.noAudioInput
        }

        let request = SFSpeechAudioBufferRecognitionRequest()
        request.requiresOnDeviceRecognition = true
        request.shouldReportPartialResults = true
        request.taskHint = .dictation
        session.recognizer = recognizer
        // Guard against a tap callback still delivering its last buffer when recording stops.
        let audioFeed = OSAllocatedUnfairLock(uncheckedState: Optional(request))
        session.audioFeed = audioFeed

        let bufferSize = AVAudioFrameCount((format.sampleRate / 10).rounded(.up))
        try input.installAudioTap(onBus: 0, bufferSize: bufferSize, format: format) { buffer, _ in
            audioFeed.withLockUnchecked { activeRequest in
                activeRequest?.append(AVAudioPCMBuffer(copying: buffer))
            }
        }
        session.engine = engine

        let id = session.id
        session.recognitionTask = recognizer.recognitionTask(with: request) {
            @Sendable [weak self] result, error in
            let transcript = result?.bestTranscription.formattedString
            let isFinal = result?.isFinal == true
            DispatchQueue.main.async { [weak self] in
                guard let self, let current = self.session, current.id == id else { return }
                if isFinal, let transcript {
                    let text = transcript.trimmingCharacters(in: .whitespacesAndNewlines)
                    self.complete(id, with: text.isEmpty ? .failure(VoiceError.noSpeech) : .success(text))
                } else if let error {
                    self.complete(id, with: .failure(error))
                } else if let transcript {
                    current.partial(transcript)
                }
            }
        }

        engine.prepare()
        try engine.start()
        session.phase = .recording
        session.partial("")
        session.timeout = Task { [weak self] in
            try? await Task.sleep(for: .seconds(60))
            guard !Task.isCancelled, let self, self.session?.id == id else { return }
            self.stop()
        }
    }

    private func complete(_ id: UUID, with result: Result<String, Error>) {
        guard let current = session, current.id == id else { return }
        cancel()
        current.done(result)
    }
}
