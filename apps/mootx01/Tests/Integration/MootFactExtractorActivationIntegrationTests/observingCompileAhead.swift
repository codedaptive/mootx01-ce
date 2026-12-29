#if os(macOS) && canImport(CoreAI)
import ModelRuntimeKit

func observingCompileAhead<T>(_ body: () async -> T) async -> (T, [(String, ModelComputeUnit)]) {
    let calls = CompileAheadCalls()
    let queue = ModelCompileAheadQueue.shared
    let id = queue.onCompiled { model, unit, _ in await calls.append(model, unit) }
    let result = await body()
    await queue.whenIdle()
    queue.removeOnCompiled(id)
    return (result, await calls.recorded())
}
#endif
