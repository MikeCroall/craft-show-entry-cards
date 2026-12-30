use crate::{
    render::{TypstInputs, render_to_bytes},
    sections::{Section, SectionGroup},
};

use base64::{Engine as _, engine::general_purpose};
use leptos::prelude::*;
use leptos_use_signal_debounce_throttle::signal_debounced;
use strum::IntoEnumIterator as _;

const DEBOUNCE_MS: f64 = 400.;
const MIN_AGE: u8 = 4;
const MAX_AGE: u8 = 16;
const PDF_FILENAME: &str = "prefilled-entry-card.pdf";

fn some_if_not_blank(signal_in: ReadSignal<String>) -> Option<String> {
    Some(signal_in.get()).filter(|s| !s.trim().is_empty())
}

fn section_options() -> impl IntoView {
    let sections: Vec<_> = Section::all_sections_with_specials_from_file().collect();

    let options_in = |group: Option<SectionGroup>| {
        sections
            .iter()
            .filter(|section| section.group() == group)
            .map(|section| view! { <option value=section.to_string()>{section.to_string()}</option> })
            .collect_view()
    };

    let groups = SectionGroup::iter()
        .map(|group| {
            let options = options_in(Some(group));
            (!options.is_empty())
                .then(|| view! { <optgroup label=group.to_string()>{options}</optgroup> })
        })
        .collect_view();

    view! {
        {groups}
        {options_in(None)}
    }
}

#[component]
pub fn App() -> impl IntoView {
    let (contact_details, set_contact_details) = signal(String::new());
    let (entrants_name, set_entrants_name) = signal(String::new());
    let (entrants_age, set_entrants_age) = signal(String::new());
    let (section, set_section) = signal(Section::None);

    let live_inputs = Memo::new(move |_| TypstInputs {
        title: PDF_FILENAME.to_string(),
        contact_details: some_if_not_blank(contact_details),
        entrants_name: some_if_not_blank(entrants_name),
        entrants_age: some_if_not_blank(entrants_age),
        section: section.get().as_input(),
    });

    let (rendered_inputs, set_rendered_inputs) = signal(live_inputs.get_untracked());
    let render_if_stale = move || {
        let live = live_inputs.get_untracked();
        if rendered_inputs.with_untracked(|rendered| *rendered != live) {
            set_rendered_inputs.set(live);
        }
    };

    let debounced_inputs: Signal<TypstInputs> = signal_debounced(live_inputs, DEBOUNCE_MS);
    Effect::new(move || {
        debounced_inputs.track();
        render_if_stale();
    });

    let pdf_src = Memo::new(move |_| {
        render_to_bytes(rendered_inputs.get())
            .inspect_err(|e| leptos::logging::error!("{e}"))
            .ok()
            .map(|raw_pdf| {
                format!(
                    "data:application/pdf;base64,{}",
                    general_purpose::STANDARD.encode(&raw_pdf)
                )
            })
    });

    let save_link = NodeRef::<leptos::html::A>::new();

    view! {
        <div id="outer-container">
            <PrivacyBanner />
            <div id="inputs-container">
                <label for="contact-details">"Contact Details"</label>
                <input
                    id="contact-details"
                    type="text"
                    bind:value=(contact_details, set_contact_details)
                />

                <label for="entrant-name">"Entrant's Name"</label>
                <input
                    id="entrant-name"
                    type="text"
                    bind:value=(entrants_name, set_entrants_name)
                />

                <label for="entrant-age">"Entrant's Age"</label>
                <div>
                    <input
                        id="entrant-age"
                        type="number"
                        min=MIN_AGE
                        max=MAX_AGE
                        bind:value=(entrants_age, set_entrants_age)
                    />
                    <span id="age-warning">
                        {format!("Must be between {MIN_AGE} and {MAX_AGE}")}
                    </span>
                </div>

                <label for="section">"Section"</label>
                <select
                    name="section"
                    id="section"
                    on:change:target=move |ev| {
                        set_section
                            .set(Section::parse_assuming_special_if_no_match(&ev.target().value()));
                        render_if_stale();
                    }
                    prop:value=move || section.get().to_string()
                >
                    {section_options()}
                </select>

                <a
                    class="button-link"
                    href=pdf_src
                    download=PDF_FILENAME
                    target="_blank"
                    node_ref=save_link
                    on:click=move |ev| {
                        render_if_stale();
                        match (save_link.get_untracked(), pdf_src.get_untracked()) {
                            (Some(link), Some(src)) => link.set_href(&src),
                            _ => ev.prevent_default(),
                        }
                    }
                >
                    "Save Pre-filled Entry Card PDF"
                </a>
            </div>
            <Show
                when=move || pdf_src.with(Option::is_some)
                fallback=|| {
                    view! {
                        <p id="render-failed">
                            "Sorry, your PDF couldn't be created. Try changing what you entered."
                        </p>
                    }
                }
            >
                <object
                    id="embed-pdf"
                    data=pdf_src
                    type="application/pdf"
                    title="Pre-filled Entry Card Preview"
                >
                    // Only shown by browsers that can't display PDFs inline
                    <p id="preview-unavailable">
                        "Preview isn't available on this device, but you can still save your PDF."
                    </p>
                </object>
            </Show>
        </div>
    }
}

#[component]
fn PrivacyBanner() -> impl IntoView {
    let (show, set_show) = signal(true);

    view! {
        <Show when=move || show.get()>
            <div id="privacy-banner">
                <div>
                    <span class="emphasize space-after">"Privacy Notice"</span>
                    "This tool does not transmit any data anywhere. All processing to generate the pre-filled pdf happens on your own device, and all data is lost when the page is closed so be sure to save your pre-filled pdf before leaving! This tool is "
                    <a href="https://github.com/MikeCroall/craft-show-entry-cards" target="_blank">
                        "open source"
                    </a>
                    "!"
                </div>
                <button type="button" on:click=move |_| set_show.set(false)>
                    Dismiss
                </button>
            </div>
        </Show>
    }
}
