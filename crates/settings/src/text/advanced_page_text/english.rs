use super::AdvancedPageText;

pub(crate) const ENGLISH: AdvancedPageText = AdvancedPageText {
    title: "Advanced",
    additional_instructions_label: "Additional instructions",
    additional_instructions_note: "Cyrano reads these instructions with every request. Write, for example, which \
                                   printer you have, which programs you use, or how you would like him to guide \
                                   you.",
    additional_instructions_load_problem: "The additional instructions could not be read, so they cannot be edited \
                                           here.",
    additional_instructions_location_problem: "The settings could not be read, so where the additional \
                                               instructions are is unknown, and they cannot be edited here.",
    guidance_instructions_label: "Instructions",
    guidance_instructions_note: "What the model receives with every request. Words in braces are filled in at the start of each conversation.",
    guidance_instructions_load_problem: "The instructions could not be read, so they cannot be edited here.",
    restore_default: "Restore the original",
};
