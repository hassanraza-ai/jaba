use zed_extension_api as zed;
struct Jaba;
impl zed::Extension for Jaba {
    fn new() -> Self {
        Self
    }
    fn language_server_command(
        &mut self,
        _: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        let command = worktree.which("jaba").ok_or("Install Jaba on PATH")?;
        Ok(zed::Command {
            command,
            args: vec!["khidmatgar".into()],
            env: vec![],
        })
    }
}
zed::register_extension!(Jaba);
