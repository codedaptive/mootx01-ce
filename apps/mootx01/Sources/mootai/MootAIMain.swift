import ArgumentParser
import MootAIProgram

/// `mootai`, the program every product process runs its models in; every
/// behaviour is in `MootAIProgram.MootAICommand`.
@main
struct MootAIMain {
    static func main() async {
        await MootAICommand.main()
    }
}
