package func declaredColumnType(schema: TableDeclaration?, columnName: String) -> ColumnType? {
    schema?.columns.first(where: { $0.name == columnName })?.type
        ?? schema?.generatedColumns.first(where: { $0.name == columnName })?.type
}
