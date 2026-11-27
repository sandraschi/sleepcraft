# craft.config.psd1 - per-repo settings for start.ps1 and scripts\release.ps1.
@{
    Name        = 'sleepcraft'
    Display     = 'SleepCraft'
    AppPackage  = 'sleepcraft-app'
    AppBin      = 'sleepcraft'
    AppSmoke    = @('--smoke')
    CliPackage  = 'sleepcraft-mcp'
    CliBin      = 'sleepcraft-mcp'
    CliSmoke    = @('--db', '{db}', 'demo', '--json')
    McpPackage  = 'sleepcraft-mcp'
    McpBin      = 'sleepcraft-mcp'
    McpArgs     = @('mcp')
    McpSmoke    = @('mcp')
    Installer   = $true
    Mcpb        = $true
}
