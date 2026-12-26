use freya::prelude::*;
use freya::query::MutationStateData;

use crate::components::{Button, Icon, IconType, TextInput};
use crate::hooks::{
    ServerAuthKeys, ServerAuthStep, mutation_is_running, use_dispatch, use_server_auth,
};
use crate::i18n::{t, tf};
use crate::theme::{colors, text_size};

#[derive(Clone, Copy, PartialEq)]
enum Step {
    SignIn,
    Register,
    /// Waiting for the code mailed to the address
    Code,
}

/// Sign in and register with the account server, which is the only place the e-mail and
/// password are ever sent to. A new account starts once the mailed code is typed in
#[derive(PartialEq)]
pub struct AccountForm {
    on_done: EventHandler<()>,
}

impl AccountForm {
    pub fn new(on_done: impl Into<EventHandler<()>>) -> Self {
        Self {
            on_done: on_done.into(),
        }
    }
}

impl Component for AccountForm {
    fn render(&self) -> impl IntoElement {
        let dispatch = use_dispatch();
        let auth = use_server_auth();

        let mut step = use_state(|| Step::SignIn);
        let email = use_state(String::new);
        let mut password = use_state(String::new);
        let mut code = use_state(String::new);
        let mut submitted = use_state(|| false);

        let on_done = self.on_done.clone();
        use_side_effect(move || {
            if !*submitted.read() {
                return;
            }
            let outcome = match &*auth.read().state() {
                MutationStateData::Settled { res, .. } => Some(res.as_ref().ok().cloned()),
                _ => None,
            };
            let Some(outcome) = outcome else { return };
            submitted.set(false);
            match outcome {
                Some(Some(account)) => {
                    password.set(String::new());
                    dispatch.play_as(&account.username);
                    on_done.call(());
                }
                Some(None) => {
                    code.set(String::new());
                    step.set(Step::Code);
                }
                None => {}
            }
        });

        let current = *step.read();
        let busy = *submitted.read() || mutation_is_running(&auth);
        let filled = !email.read().trim().is_empty()
            && !password.read().is_empty()
            && (current != Step::Code || !code.read().trim().is_empty());
        let error = (!busy)
            .then(|| match &*auth.read().state() {
                MutationStateData::Settled { res: Err(err), .. } => Some(err.to_string()),
                _ => None,
            })
            .flatten();

        let send = EventHandler::new(move |step: ServerAuthStep| {
            if email.peek().trim().is_empty()
                || password.peek().is_empty()
                || *submitted.peek()
                || matches!(&step, ServerAuthStep::Confirm { code } if code.is_empty())
            {
                return;
            }
            submitted.set(true);
            auth.mutate(ServerAuthKeys {
                email: email.peek().trim().to_string(),
                password: password.peek().clone(),
                step,
            });
        });
        let submit = EventHandler::new({
            let send = send.clone();
            move |()| {
                send.call(match *step.peek() {
                    Step::SignIn => ServerAuthStep::SignIn,
                    Step::Register => ServerAuthStep::SendCode,
                    Step::Code => ServerAuthStep::Confirm {
                        code: code.peek().trim().to_string(),
                    },
                });
            }
        });

        let field = {
            let submit = submit.clone();
            move |title: &'static str, value: State<String>, placeholder: &'static str, mode| {
                let submit = submit.clone();
                rect()
                    .vertical()
                    .width(Size::fill())
                    .spacing(6.)
                    .child(
                        label()
                            .text(title)
                            .font_size(text_size(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .color(colors::fg_secondary()),
                    )
                    .child(
                        TextInput::new(value)
                            .width(Size::fill())
                            .placeholder(placeholder)
                            .mode(mode)
                            .enabled(!busy)
                            .on_submit(move |_| submit.call(())),
                    )
                    .into_element()
            }
        };

        let (action, switch_text, switch_to) = match current {
            Step::SignIn => (
                "oneclient.components.account_form.login",
                "oneclient.components.account_form.no_account",
                Step::Register,
            ),
            Step::Register => (
                "oneclient.components.account_form.register",
                "oneclient.components.account_form.have_account",
                Step::SignIn,
            ),
            Step::Code => (
                "oneclient.components.account_form.confirm",
                "oneclient.components.account_form.change_email",
                Step::Register,
            ),
        };
        let note = match current {
            Step::SignIn => None,
            Step::Register => {
                Some(t("oneclient.components.account_form.password_warning").to_string())
            }
            Step::Code => Some(tf(
                "oneclient.components.account_form.code_sent",
                &[&email.read().trim()],
            )),
        };

        rect()
            .vertical()
            .width(Size::fill())
            .spacing(12.)
            .maybe(current != Step::Code, |el| {
                el.child(field(
                    t("oneclient.components.account_form.email"),
                    email,
                    t("oneclient.components.account_form.email_placeholder"),
                    InputMode::Shown,
                ))
                .child(field(
                    t("oneclient.components.account_form.password"),
                    password,
                    t("oneclient.components.account_form.password_placeholder"),
                    InputMode::Hidden('•'),
                ))
            })
            .maybe_child(note.map(|note| {
                label()
                    .text(note)
                    .width(Size::fill())
                    .font_size(text_size(12.))
                    .color(colors::fg_secondary())
                    .into_element()
            }))
            .maybe(current == Step::Code, |el| {
                el.child(field(
                    t("oneclient.components.account_form.code"),
                    code,
                    t("oneclient.components.account_form.code_placeholder"),
                    InputMode::Shown,
                ))
            })
            .maybe_child(error.map(|message| {
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .content(Content::Flex)
                    .cross_align(Alignment::Center)
                    .spacing(6.)
                    .child(
                        Icon::new(IconType::AlertTriangle)
                            .size(14.)
                            .color(colors::danger()),
                    )
                    .child(
                        label()
                            .text(message)
                            .width(Size::flex(1.))
                            .font_size(text_size(12.))
                            .color(colors::danger()),
                    )
                    .into_element()
            }))
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .content(Content::wrap_spacing(8.))
                    .cross_align(Alignment::Center)
                    .spacing(8.)
                    .child(
                        Button::new()
                            .primary()
                            .enabled(filled && !busy)
                            .on_press(move |_| submit.call(()))
                            .text(if busy {
                                t("oneclient.components.account_form.working")
                            } else {
                                t(action)
                            }),
                    )
                    .child(
                        Button::new()
                            .ghost()
                            .enabled(!busy)
                            .on_press(move |_| step.set(switch_to))
                            .text(t(switch_text)),
                    )
                    .maybe_child((current == Step::Code).then(|| {
                        Button::new()
                            .ghost()
                            .enabled(!busy)
                            .on_press(move |_| send.call(ServerAuthStep::SendCode))
                            .text(t("oneclient.components.account_form.resend"))
                    })),
            )
    }
}
