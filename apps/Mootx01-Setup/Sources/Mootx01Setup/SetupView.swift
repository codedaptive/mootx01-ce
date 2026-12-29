// SetupView.swift
//
// The main view for the setup assistant. Shows detected MCP clients
// with checkboxes, a connect button, and transitions to a completion
// screen. Designed to feel native and minimal — one screen, one action.
//
// Over 150 lines: every subview is a private member of the view, and several read
// the private `@State viewModel`, so splitting it would need widened access.

import SwiftUI
import MootInstallerCore

struct SetupView: View {
    @State private var viewModel = SetupViewModel()

    private var depthHint: String {
        switch viewModel.depth {
        case .server: return SetupText.hintServer.resolve()
        case .skills: return SetupText.hintSkills.resolve()
        case .plugin: return SetupText.hintPlugin.resolve()
        }
    }

    var body: some View {
        VStack(spacing: 0) {
            header
                .padding(.top, 32)
                .padding(.bottom, 20)
                .padding(.horizontal, 32)

            Divider()

            switch viewModel.phase {
            case .detecting:
                detectingView
            case .selecting:
                selectingView
            case .installing:
                installingView
            case .complete:
                completionView
            case .error(let message):
                errorView(message)
            }
        }
        .frame(minWidth: 520, maxWidth: 520, minHeight: 480)
        .background(.background)
        .onAppear {
            viewModel.detect()
        }
    }

    // MARK: - Header

    private var header: some View {
        VStack(spacing: 8) {
            Image(systemName: "memorychip")
                .font(.system(size: 40))
                .foregroundStyle(Color.accentColor)

            Text(SetupText.headerTitle.resolve())
                .font(.title.bold())

            Text(SetupText.headerSubtitle.resolve())
                .font(.subheadline)
                .foregroundStyle(.secondary)
        }
    }

    // MARK: - Detecting

    private var detectingView: some View {
        VStack {
            Spacer()
            ProgressView(SetupText.detectingProgress.resolve())
            Spacer()
        }
        .frame(maxWidth: .infinity)
    }

    // MARK: - Selecting

    private var selectingView: some View {
        VStack(spacing: 0) {
            ScrollView {
                VStack(spacing: 2) {
                    ForEach(viewModel.clients) { item in
                        ClientRowView(item: item) {
                            viewModel.toggle(item.id)
                        }
                    }
                }
                .padding(.horizontal, 24)
                .padding(.vertical, 16)
            }

            Divider()

            // Integration depth — the user chooses; don't silently force one.
            VStack(alignment: .leading, spacing: 6) {
                Text(SetupText.selectingIntegration.resolve())
                    .font(.caption)
                    .foregroundStyle(.secondary)
                Picker(SetupText.selectingIntegration.resolve(), selection: $viewModel.depth) {
                    Text(SetupText.depthServer.resolve()).tag(InstallDepth.server)
                    Text(SetupText.depthSkills.resolve()).tag(InstallDepth.skills)
                    Text(SetupText.depthPlugin.resolve()).tag(InstallDepth.plugin)
                }
                .pickerStyle(.segmented)
                .labelsHidden()
                Text(depthHint)
                    .font(.caption2)
                    .foregroundStyle(.secondary)
            }
            .padding(.horizontal, 24)
            .padding(.vertical, 12)

            if !viewModel.convergenceMessage.isEmpty {
                convergenceMessageView
                    .padding(.bottom, 12)
            }

            Divider()

            HStack {
                if viewModel.detectedCount > 0 {
                    Text(SetupText.detectedClients(viewModel.detectedCount))
                        .font(.caption)
                        .foregroundStyle(.secondary)
                } else {
                    Text(SetupText.noneDetected.resolve())
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }

                Spacer()

                Button(SetupText.skip.resolve()) {
                    NSApplication.shared.terminate(nil)
                }
                .keyboardShortcut(.cancelAction)

                Button(SetupText.connect.resolve()) {
                    viewModel.install()
                }
                .keyboardShortcut(.defaultAction)
                .disabled(!viewModel.canInstall)
            }
            .padding(.horizontal, 24)
            .padding(.vertical, 16)
        }
    }

    // MARK: - Installing

    private var installingView: some View {
        VStack {
            Spacer()
            ProgressView(SetupText.installingProgress.resolve())
            Spacer()
        }
        .frame(maxWidth: .infinity)
    }

    // MARK: - Complete

    private var completionView: some View {
        VStack(spacing: 16) {
            Spacer()

            Image(systemName: "checkmark.circle.fill")
                .font(.system(size: 48))
                .foregroundStyle(.green)

            Text(SetupText.completeTitle.resolve())
                .font(.title2.bold())

            if !viewModel.results.isEmpty {
                VStack(alignment: .leading, spacing: 4) {
                    ForEach(viewModel.results, id: \.self) { name in
                        Label(name, systemImage: "checkmark")
                            .font(.body)
                            .foregroundStyle(.primary)
                    }
                }
            }

            if !viewModel.skipped.isEmpty {
                VStack(alignment: .leading, spacing: 4) {
                    ForEach(viewModel.skipped, id: \.self) { msg in
                        Label(msg, systemImage: "exclamationmark.triangle")
                            .font(.caption)
                            .foregroundStyle(.orange)
                    }
                }
            }

            if !viewModel.convergenceMessage.isEmpty {
                convergenceMessageView
            }

            Text(SetupText.completeRestart.resolve())
                .font(.subheadline)
                .foregroundStyle(.secondary)
                .padding(.top, 8)

            Spacer()

            Divider()

            HStack {
                Spacer()
                Button(SetupText.done.resolve()) {
                    NSApplication.shared.terminate(nil)
                }
                .keyboardShortcut(.defaultAction)
            }
            .padding(.horizontal, 24)
            .padding(.vertical, 16)
        }
    }

    /// Background convergence stays visible independently of Connect's result.
    private var convergenceMessageView: some View {
        VStack(alignment: .leading, spacing: 4) {
            ForEach(Array(viewModel.convergenceMessage.enumerated()), id: \.offset) { _, line in
                Text(line)
            }
        }
        .font(.footnote)
        .foregroundStyle(.secondary)
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.horizontal, 24)
    }

    // MARK: - Error

    private func errorView(_ message: String) -> some View {
        VStack(spacing: 16) {
            Spacer()

            Image(systemName: "exclamationmark.triangle.fill")
                .font(.system(size: 48))
                .foregroundStyle(.red)

            Text(SetupText.errorTitle.resolve())
                .font(.title2.bold())

            Text(message)
                .font(.body)
                .foregroundStyle(.secondary)
                .multilineTextAlignment(.center)
                .padding(.horizontal, 32)

            Spacer()

            Divider()

            HStack {
                Spacer()
                Button(SetupText.close.resolve()) {
                    NSApplication.shared.terminate(nil)
                }
                .keyboardShortcut(.defaultAction)
            }
            .padding(.horizontal, 24)
            .padding(.vertical, 16)
        }
    }
}
