# Code signing policy

GL1F0 Studio 1.0.3 is **unsigned**. Signing through [SignPath Foundation](https://signpath.org/) is disabled pending acceptance and configuration. No sponsorship or certificate is claimed. Compare downloads with the SHA-256 manifest in the [release](https://github.com/lucaseodr/GL1F0/releases).

- Committer, reviewer and release approver — [Lucas Reis (lucaseodr)](https://github.com/lucaseodr).
- External contributions require maintainer review. Review changes to dependencies, build scripts, assets and CI before tagging. Signing requires multi-factor authentication for maintainers and manual approval of each request.
- Only GitHub-hosted builds of reviewed version tags from this repository are eligible. The signing workflow covers the player, converter and MCP server, followed by the installer built from those executables. Failure stops the release. Publication requires separate review.
- See the [privacy policy](#privacy-policy) and [release configuration](CONTRIBUTING.md#signpath).

## Privacy policy

GL1F0 does not send analytics, usage data or crash reports. Playback runs locally. Projects, media, presets and preferences are stored in the selected data folder or the portable locations described in the README. The optional login setting uses the current user's Windows startup registry entry. Uninstalling preserves personal files.

Optional audio response analyzes system output locally. Pointer effects and performance indicators use local Windows data. These features do not upload audio, input events or system metrics.

The converter contacts a user-selected AI endpoint only when explicitly invoked with an AI option. It sends the prompt, model, style instructions and any configured authentication header. Vision mode also sends a preview of up to three frames. The chosen provider's privacy and retention policies apply.

The MCP server uses local standard input and output. A connected client can read or edit projects and request previews in its workspace. That client may share data with its configured provider. Consult both privacy policies and use a dedicated workspace.

# Reporting a vulnerability

Please use [private vulnerability reporting](https://github.com/lucaseodr/GL1F0/security/advisories/new) for sensitive reports. Include the GL1F0 version, Windows build, steps to reproduce and the impact. Omit API keys and personal files. Avoid posting sensitive details in public issues.

Use the latest stable release. Review the files in the MCP workspace before connecting a client. AI providers may receive project content or previews through your client. To isolate a project, launch `glifo-mcp.exe --workspace <folder>` with a dedicated directory.
