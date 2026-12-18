use super::{HelpersPageText, month_name};
use crate::helpers::key_received_date::KeyReceivedDate;

pub(crate) const ENGLISH: HelpersPageText = HelpersPageText {
    title: "Remote support",
    introduction: "A helper is someone you trust. In a remote support session they see your screen, talk to you and \
                   show you where to click.",
    your_profile: "How your helpers see you",
    your_name_hint: "What’s your name?",
    name_needed: "First write your name and save it: your helpers see it.",
    your_profile_save_failed: "Your name cannot be saved.",
    your_helpers: "Your helpers",
    add_helper: "Add a helper",
    name_hint: "What’s their name?",
    choose_photo: "Choose a photo",
    change_photo: "Change the photo",
    pictures: "Pictures",
    generate_pairing_code: "Generate code",
    save: "Save",
    cancel: "Cancel",
    close: "Close",
    no_key_yet: "Doesn’t have the key yet",
    waiting: "Waiting",
    pairing_instruction_template: "{name} opens {address} and types this code. \
                                   It lasts 10 minutes and works only once. \
                                   Give it only to someone you know and trust, never to someone who called you.",
    key_received: "Has received the key",
    edit_template: "Edit {name}",
    remove_template: "Remove {name}",
    photo_unreadable: "This picture can’t be used. Choose another one.",
    save_failed: "The helper cannot be saved.",
    pairing_failed: "I can’t generate the code. Try again in a while.",
    pairing_expired: "The code is no longer valid. Generate a new one.",
    wrong_pairing_code: "The code typed didn’t match, or the connection was interrupted. Generate a new one.",
    remove_failed: "The helper cannot be removed.",
    load_problem: "The helpers cannot be read.",
    key_since: english_key_since,
};

const ENGLISH_MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

fn english_key_since(key_received_date: KeyReceivedDate, show_year: bool) -> String {
    let month = month_name(&ENGLISH_MONTHS, key_received_date);
    let year = if show_year { format!(" {}", key_received_date.year) } else { String::new() };
    format!("Has had the key since {} {month}{year}", key_received_date.day)
}
