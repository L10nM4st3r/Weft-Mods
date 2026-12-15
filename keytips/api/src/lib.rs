use weft_sdk::*;

pub static DISABLED_KEYWORDS: TextConfig = TextConfig::named("disabled_keywords");
pub static DISABLED_STATS: TextConfig = TextConfig::named("disabled_stats");

weft_sdk::abi::data! {
    /// Keytips tooltip data.
    pub struct KeytipsTooltip {
        // List of all keywords this item or block uses. Blocks by default have the "placeable" keyword.
        pub id: String,
        // List of all keywords this item or block uses. Blocks by default have the "placeable" keyword.
        pub keywords: Vec<String>,
        // List of all stats this item or block uses. Use a colon to seperate the key/value.
        pub stats: Vec<String>,
        // The description this item uses. Displayed at the top of the tooltip when pessing shift.
        pub description: String,
        // The flavor text this item uses. Displayed at the bottom of the tooltip when pessing shift.
        pub flavor_text: String,
        // Additional text, shown below keywords.
        pub bottom_text: String,
    }
}

impl KeytipsTooltip {
    /// Creates a new tooltip data.
    pub fn new(id: &str) -> KeytipsTooltip {
        KeytipsTooltip::edit(id)
    }

    pub fn edit(id: &str) -> KeytipsTooltip {
        let new_id = if let Some(index) = id.find('[') {
            let mut s = id.to_string();
            s.truncate(index);
            s
        } else {
            id.to_string()
        };

        KeytipsTooltip {
            id: new_id,
            keywords: vec![],
            stats: vec![],
            description: "".to_string(),
            flavor_text: "".to_string(),
            bottom_text: "".to_string(),
        }
    }

    /// Looks for a registered tooltip with the given id.
    pub fn find(item_name: &str) -> Option<KeytipsTooltip> {
        let new_id = if let Some(index) = item_name.find('[') {
            let mut s = item_name.to_string();
            s.truncate(index);
            s
        } else {
            item_name.to_string()
        };

        let Some(record) = Record::lookup(format!("keytips:{new_id}").as_str()) else { return None };
        TOOLTIP_ENTRY.on_record(record)
    }

    /// Checks if a tooltip exists. See also `exists()`.
    pub fn exists(item_name: &str) -> bool {
        let new_id = if let Some(index) = item_name.find('[') {
            let mut s = item_name.to_string();
            s.truncate(index);
            s
        } else {
            item_name.to_string()
        };

        let Some(record) = Record::lookup(format!("keytips:{new_id}").as_str()) else { return false };

        let out = TOOLTIP_ENTRY.on_record(record);
        out.is_none()
    }

    /// Checks if a tooltip exists for an item id. See also `has()`.
    pub fn has(item_id: u32) -> bool {
        KeytipsTooltip::exists(item_name(item_id))
    }

    /// Checks if a tooltip exists.
    pub fn register(self, r: &mut Registry) {
        let record = Record::generated(format!("keytips:{}", self.id));
        r.record(record).set(&TOOLTIP_ENTRY, self);
    }

    /// Sets the description for this entry. If it already had one, this will replace it.
    pub fn set_description(mut self, description: &str) -> KeytipsTooltip {
        self.description = description.to_string();
        self
    }

    /// Sets the flavor text for this entry. If it already had one, this will replace it.
    pub fn set_flavor_text(mut self, flavor_text: &str) -> KeytipsTooltip {
        self.flavor_text = flavor_text.to_string();
        self
    }

    /// Sets the bottom text for this entry. If it already had one, this will replace it.
    pub fn set_bottom_text(mut self, bottom_text: &str) -> KeytipsTooltip {
        self.bottom_text = bottom_text.to_string();
        self
    }

    /// Will add to the existing description if one exists, on a seperate line. If there is no description on this tooltip, it adds one.
    pub fn append_description(mut self, description: &str) -> KeytipsTooltip {
        if self.description.is_empty() {
            return self.set_description(description);
        }
        self.description += &("\n".to_string() + description);
        self
    }

    /// Will add to the existing flavor text if it exists, on a seperate line. If there is no flavor text on this tooltip, it adds one.
    pub fn append_flavor_text(mut self, flavor_text: &str) -> KeytipsTooltip {
        if self.flavor_text.is_empty() {
            return self.set_flavor_text(flavor_text);
        }
        self.flavor_text += &("\n".to_string() + flavor_text);
        self
    }

    /// Will add to the existing bottom text if it exists, on a seperate line. If there is no bottom text on this tooltip, it adds one.
    pub fn append_bottom_text(mut self, bottom_text: &str) -> KeytipsTooltip {
        if self.bottom_text.is_empty() {
            return self.set_bottom_text(bottom_text);
        }
        self.bottom_text += &("\n".to_string() + bottom_text);
        self
    }

    /// Adds a keyword to the item, if it is not already added to it.
    pub fn add_keyword(mut self, keyword: &str) -> KeytipsTooltip {
        if !self.keywords.iter().any(|existing| existing == keyword) {
            self.keywords.push(keyword.to_string());
        }
        self
    }

    /// Adds a stat to the item. If the stat is already there, replaces the stat.
    /// Stats use the "stat:value" format, e.g. `KeytipsTooltip::new().add_stat("consumes_energy:16")`.
    /// Some stats can have more than one value, just seperate all of them with colons.
    pub fn add_stat(mut self, stat: &str) -> KeytipsTooltip {
        let stat_name = stat.split_once(':').map_or(stat, |(name, _)| name);
        self = self.remove_stat(stat_name);

        self.stats.push(stat.to_string());

        self
    }

    /// Removes a keyword from this tooltip.
    pub fn remove_keyword(mut self, keyword: &str) -> KeytipsTooltip {
        if let Some(index) = self.keywords.iter().position(|s| *s == keyword) {
            self.keywords.remove(index);
        }
        self
    }

    /// Removes a stat from this tooltip.
    pub fn remove_stat(mut self, stat: &str) -> KeytipsTooltip {
        if let Some(index) = self
            .stats
            .iter()
            .position(|s| s.starts_with(&format!("{stat}:")))
        {
            self.stats.remove(index);
        }
        self
    }

    /// Generates the raw formatted text for this tooltip. Do not call this function during `init`.
    pub fn generate_tooltip_text(self, tip: &Tooltip) -> (String, u32) {
        let disabled_keywords = format!(",{},", DISABLED_KEYWORDS.get()).replace(" ", "");
        let disabled_stats = format!(",{},", DISABLED_STATS.get()).replace(" ", "");
        let mut description_lines = 1;

        let mut tooltip_keywords: String = self
            .keywords
            .iter()
            .filter_map(|keyword| {
                if !disabled_keywords.contains(&format!(",{},", keyword)) {
                    return Some(format!("{{lang:keytips.keyword.{}}}", keyword));
                }
                None
            })
            .collect::<Vec<_>>()
            .join(" ");

        let tooltip_stats = self
            .stats
            .iter()
            .filter_map(|stat| {
                let stat_name = stat.split_once(':').map_or(stat as &str, |(name, _)| name);

                if !disabled_stats.contains(&format!(",{},", stat_name)) {
                    let mut parts = stat.split(':');
                    let keyword = parts.next()?;
                    let key = format!("keytips.stat.{keyword}");
                    if !tip.has_translation(&key) {
                        return None;
                    }
                    let template = tip.translate(&key, &[]);
                    let mut text = template;
                    for (index, value) in parts.enumerate() {
                        text = text.replace(&format!("{{{index}}}"), value);
                    }
                    return Some(text);
                }
                None
            })
            .collect::<Vec<_>>()
            .join("\n");

        let mut tooltip_extra = String::new();

        let description_key1 = format!("item.{}.tooltip", self.id.replace(":", "."));
        let description_key2 = format!("block.{}.tooltip", self.id.replace(":", "."));
        let description_key3 = format!("keytips.description.{}", self.id);
        let flavor_text_key = format!("keytips.flavor_text.{}", self.id);
        let bottom_text_key = format!("keytips.bottom_text.{}", self.id);

        fn translate_or_empty(tip: &Tooltip, key: &str) -> String {
            if !tip.has_translation(&key) {
                return "".to_string();
            }
            tip.translate(&key, &[])
        }
        let description_lang1 = translate_or_empty(tip, &description_key1);
        let description_lang2 = translate_or_empty(tip, &description_key2);
        let description_lang3 = translate_or_empty(tip, &description_key3);
        let flavor_text_lang = translate_or_empty(tip, &flavor_text_key);
        let bottom_text_lang = translate_or_empty(tip, &bottom_text_key);

        let mut description = self.description.clone();
        let mut flavor_text = self.flavor_text.clone();
        let mut bottom_text = self.bottom_text.clone();

        if description_lang3 != description_key3 {
            description += &format!("{}{}", if description.is_empty() { "" } else { "\n" }, description_lang3);
        } else if description_lang1 != description_key1 {
            description += &format!(
                "{}{}",
                if description.is_empty() { "" } else { "\n" },
                description_lang1.replace("Hold [Left Shift] for details", "")
            );
        } else if description_lang2 != description_key2 {
            description += &format!(
                "{}{}",
                if description.is_empty() { "" } else { "\n" },
                description_lang2.replace("Hold [Left Shift] for details", "")
            );
        }

        if description_lang1 != description_key1 || description_lang2 != description_key2 {
            description_lines += 1;
        }

        if flavor_text_lang != flavor_text_key {
            flavor_text += &format!("{}{}", if flavor_text.is_empty() { "" } else { "\n" }, flavor_text_lang);
        }
        if bottom_text_lang != bottom_text_key {
            bottom_text += &format!("{}{}", if bottom_text.is_empty() { "" } else { "\n" }, bottom_text_lang);
        }

        if !description.is_empty() {
            tooltip_extra.push_str(format!("{{color:keytips_description}}{}{{color:default}}", description).as_str());
        }

        if !tooltip_stats.is_empty() {
            if !tooltip_extra.is_empty() {
                tooltip_extra.push_str("\n\n");
            }
            tooltip_extra.push_str(format!("{}{{color:default}}", tooltip_stats).as_str());
        }

        if !flavor_text.is_empty() {
            if !tooltip_extra.is_empty() {
                tooltip_extra.push_str("\n\n");
            }
            tooltip_extra.push_str(format!("{{color:keytips_flavor_text}}{}{{color:default}}", flavor_text).as_str());
        }

        if !tooltip_extra.is_empty() {
            if tooltip_keywords.is_empty() {
                tooltip_extra = format!(
                    "{{on_key:!core:sneak}}{{#f5fc2f}}...{{color:default}}{{/on_key}}{{on_key:core:sneak}}{}{{/on_key}}",
                    tooltip_extra
                );
            } else {
                tooltip_extra = format!(
                    "{{on_key:!core:sneak}}{{#f5fc2f}}...{{color:default}}{{/on_key}}{{on_key:core:sneak}}{}\n{{/on_key}}\n",
                    tooltip_extra
                );
            }
        }

        if !bottom_text.is_empty() {
            if tooltip_keywords.is_empty() {
                tooltip_keywords.push_str(format!("{{color:keytips_description}}{}{{color:default}}", bottom_text).as_str())
            } else {
                tooltip_keywords.push_str(format!("\n{{color:keytips_description}}{}{{color:default}}", bottom_text).as_str())
            };
        }

        ((tooltip_extra + &tooltip_keywords).replace("\\n", "\n"), description_lines)
    }
}

pub static TOOLTIP_ENTRY: Component<KeytipsTooltip> = Component::named("keytips:tooltip_entry");
