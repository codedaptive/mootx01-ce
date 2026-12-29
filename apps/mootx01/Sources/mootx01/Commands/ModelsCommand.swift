import ArgumentParser

struct ModelsCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "models",
        abstract: "Install the fact-extraction model packages a models manifest names.",
        subcommands: [ModelsInstallCommand.self]
    )
}
