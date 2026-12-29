import AriaMCPWire
import ServingLib

struct DispatcherToolListSource: MCPToolListSource {
    let dispatcher: ARIA_MCPDispatcher

    func toolDescriptors() async -> [MCPToolDescriptor] {
        if dispatcher.firstPartyIdentity != nil, dispatcher.firstPartyProviderCallContext != nil {
            var authenticatedTools: [ProjectedTool] = []
            if let firstPartyProvider = dispatcher.firstPartyProvider {
                authenticatedTools.append(contentsOf: await firstPartyProvider.firstPartyProviderToolList)
            }
            if let communityHandler = dispatcher.communityHandler {
                authenticatedTools.append(contentsOf: communityHandler.communityToolList)
            }
            return authenticatedTools.map(Self.descriptor)
        }
        return dispatcher.tools.map(Self.descriptor)
    }

    private static func descriptor(_ tool: ProjectedTool) -> MCPToolDescriptor {
        MCPToolDescriptor(
            name: tool.name,
            description: tool.description,
            inputSchema: tool.inputSchema,
            outputSchema: tool.outputSchema,
            annotations: tool.annotations
        )
    }
}
