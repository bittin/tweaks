use crate::app::App;
use crate::app::context::ContextPage;
use crate::app::message::Message;

use super::Cosmic;

impl Cosmic {
    pub fn context_drawer<'a>(app: &'a App) -> cosmic::widget::ContextDrawer<'a, Message> {
        let content = match app.cosmic.context_page {
            ContextPage::About => {
                cosmic::widget::about(&app.cosmic.about, |url| Message::Open(url.to_string()))
            }
            ContextPage::Settings => app.settings(),
        };

        cosmic::widget::context_drawer(content, Message::ToggleContextDrawer)
            .title(app.cosmic.context_page.title())
    }
}
