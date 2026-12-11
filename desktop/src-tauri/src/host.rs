use std::sync::Arc;
use std::time::Duration;

use presto_bridge::{AgentAsk, Host, PasskeyPrompt, SavePrompt};
use presto_local::biometric;
use serde_json::json;
use tauri::AppHandle;

use crate::app::AppCore;

pub struct AppHost {
    pub core: Arc<AppCore>,
    pub app: AppHandle,
}

impl AppHost {
    pub(crate) fn touch_id(&self, reason: &str) -> Option<bool> {
        let home = self.core.home().ok()?;
        if !self.core.bio_available(&home) {
            return None;
        }
        biometric::authenticate(reason).ok()
    }
}

impl Host for AppHost {
    fn approve_agent(&self, ask: &AgentAsk) -> bool {
        if !self.core.agent_allowed(&ask.item) {
            return false;
        }
        let ko = self.core.korean();
        let why = ask.why.as_deref().filter(|w| !w.trim().is_empty());
        let reason = match (ko, why) {
            (true, Some(w)) => format!(
                "{}가 “{}”(으)로 로그인하도록 허용 (이유: {w})",
                ask.agent, ask.title
            ),
            (true, None) => format!("{}가 “{}”(으)로 로그인하도록 허용", ask.agent, ask.title),
            (false, Some(w)) => format!("let {} sign in with “{}” ({w})", ask.agent, ask.title),
            (false, None) => format!("let {} sign in with “{}”", ask.agent, ask.title),
        };
        if let Some(answer) = self.touch_id(&reason) {
            return answer;
        }
        crate::show_main(&self.app);
        self.core.ask(
            "agent-ask",
            json!({ "agent": ask.agent, "title": ask.title, "item": ask.item, "why": ask.why }),
            Duration::from_secs(60),
        )
    }

    fn ask_save(&self, prompt: &SavePrompt) -> bool {
        crate::show_main(&self.app);
        self.core.ask(
            "save-ask",
            json!({ "url": prompt.url, "title": prompt.title, "username": prompt.username, "update": prompt.update.is_some() }),
            Duration::from_secs(120),
        )
    }

    fn ask_passkey(&self, prompt: &PasskeyPrompt) -> bool {
        let ko = self.core.korean();
        let reason = match (ko, prompt.create) {
            (true, true) => format!("{}에 {} 패스키 저장", prompt.rp_id, prompt.user_name),
            (true, false) => format!(
                "{}에 {}(으)로 패스키 로그인",
                prompt.rp_id, prompt.user_name
            ),
            (false, true) => format!(
                "save a passkey for {} on {}",
                prompt.user_name, prompt.rp_id
            ),
            (false, false) => format!(
                "sign in to {} as {} with a passkey",
                prompt.rp_id, prompt.user_name
            ),
        };
        if let Some(answer) = self.touch_id(&reason) {
            return answer;
        }
        crate::show_main(&self.app);
        self.core.ask(
            "passkey-ask",
            json!({ "create": prompt.create, "rpId": prompt.rp_id, "userName": prompt.user_name, "title": prompt.title }),
            Duration::from_secs(60),
        )
    }

    fn show_unlock(&self) {
        crate::show_main(&self.app);
        self.core.forget_cache();
        use tauri::Emitter;
        let _ = self.app.emit("show-unlock", json!({}));
    }

    fn app(
        &self,
        action: &str,
        args: &serde_json::Value,
        agent: Option<&str>,
    ) -> Result<serde_json::Value, presto_bridge::Fail> {
        self.remote(action, args, agent)
    }

    fn changed(&self) {
        self.core.forget_cache();
        use tauri::Emitter;
        let _ = self.app.emit("changed", json!({ "from": "bridge" }));
    }
}
