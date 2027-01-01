use std::{borrow::Cow, fmt::Write};

use rustc_hash::{FxHashMap, FxHashSet};

use crate::{RuleCategory, RuleFixMeta, rules::RULES};

pub struct RuleTable {
    pub sections: Vec<RuleTableSection>,
    pub total: usize,
    pub turned_on_by_default_count: usize,
    pub rules_with_fixes: usize,
}

pub struct RuleTableSection {
    pub rows: Vec<RuleTableRow>,
    pub category: RuleCategory,
    pub rule_column_width: usize,
    pub plugin_column_width: usize,
}

pub struct RuleTableRow {
    pub name: &'static str,
    pub plugin: String,
    pub category: RuleCategory,
    #[cfg(feature = "ruledocs")]
    pub version: &'static str,
    #[cfg(feature = "ruledocs")]
    pub documentation: Option<&'static str>,
    #[cfg(feature = "ruledocs")]
    pub schema: Option<schemars::schema::Schema>,

    pub turned_on_by_default: bool,
    pub autofix: RuleFixMeta,
    pub is_tsgolint_rule: bool,
}

impl Default for RuleTable {
    fn default() -> Self {
        Self::new(None)
    }
}

impl RuleTable {
    #[expect(clippy::allow_attributes)]
    #[allow(unused, unused_mut)]
    pub fn new(mut generator: Option<&mut schemars::SchemaGenerator>) -> Self {
        let default_plugin_names = ["eslint", "unicorn", "typescript", "oxc"];

        let default_rules = RULES
            .iter()
            .filter(|rule| {
                rule.category() == RuleCategory::Correctness
                    && default_plugin_names.contains(&rule.plugin_name())
            })
            .map(|rule| (rule.plugin_name(), rule.name()))
            .collect::<FxHashSet<(&str, &str)>>();

        let mut rows = RULES
            .iter()
            .map(|rule| {
                let name = rule.name();
                let plugin = rule.plugin_name();
                RuleTableRow {
                    name,
                    #[cfg(feature = "ruledocs")]
                    version: rule.version(),
                    #[cfg(feature = "ruledocs")]
                    documentation: rule.documentation(),
                    #[cfg(feature = "ruledocs")]
                    schema: generator.as_mut().and_then(|g| rule.schema(g)),
                    plugin: plugin.to_string(),
                    category: rule.category(),
                    turned_on_by_default: default_rules.contains(&(plugin, name)),
                    autofix: rule.fix(),
                    is_tsgolint_rule: rule.is_tsgolint_rule(),
                }
            })
            .collect::<Vec<_>>();

        let total = rows.len();

        rows.sort_unstable_by(|a, b| a.plugin.cmp(&b.plugin).then(a.name.cmp(b.name)));

        let rules_with_fixes = rows.iter().filter(|r| r.autofix.has_fix()).count();

        let mut rows_by_category = rows.into_iter().fold(
            FxHashMap::default(),
            |mut map: FxHashMap<RuleCategory, Vec<RuleTableRow>>, row| {
                map.entry(row.category).or_default().push(row);
                map
            },
        );

        let sections = [
            RuleCategory::Correctness,
            RuleCategory::Perf,
            RuleCategory::Restriction,
            RuleCategory::Suspicious,
            RuleCategory::Pedantic,
            RuleCategory::Style,
            RuleCategory::Nursery,
        ]
        .into_iter()
        .filter_map(|category| {
            let rows = rows_by_category.remove(&category)?;
            let rule_column_width = rows.iter().map(|r| r.name.len()).max()?;
            let plugin_column_width = rows.iter().map(|r| r.plugin.len()).max()?;
            Some(RuleTableSection { rows, category, rule_column_width, plugin_column_width })
        })
        .collect::<Vec<_>>();

        RuleTable {
            total,
            sections,
            turned_on_by_default_count: default_rules.len(),
            rules_with_fixes,
        }
    }
}

impl RuleTableSection {
    /// Internal helper that renders a markdown table for this section.
    ///
    /// When `enabled` is [`Some`], an "Enabled?" column is added and the set
    /// is used to determine which rules are enabled. When `enabled` is
    /// [`None`], the column is omitted (used by docs rendering).
    fn render_markdown_table_inner(&self, enabled: Option<&FxHashSet<(&str, &str)>>) -> String {
        const FIX_EMOJI_COL_WIDTH: usize = 10;
        const DEFAULT_EMOJI_COL_WIDTH: usize = 9;
        const ENABLED_EMOJI_COL_WIDTH: usize = 10;
        /// text width, leave 2 spaces for padding
        const FIX: usize = FIX_EMOJI_COL_WIDTH - 2;
        const DEFAULT: usize = DEFAULT_EMOJI_COL_WIDTH - 2;
        const ENABLED: usize = ENABLED_EMOJI_COL_WIDTH - 2;

        let include_enabled = enabled.is_some();

        let mut s = String::new();
        let category = &self.category;
        let rows: &Vec<RuleTableRow> = &self.rows;
        let rule_width = self.rule_column_width;
        let plugin_width = self.plugin_column_width;
        writeln!(s, "## {} ({})", category, rows.len()).unwrap();

        writeln!(s, "{}", category.description()).unwrap();

        let x = "";
        if include_enabled {
            writeln!(
                s,
                "| {:<rule_width$} | {:<plugin_width$} | Default | Enabled? | Fixable? |",
                "Rule name", "Source"
            )
            .unwrap();
            writeln!(
                s,
                "| {x:-<rule_width$} | {x:-<plugin_width$} | {x:-<7} | {x:-<8} | {x:-<8} |"
            )
            .unwrap();
        } else {
            writeln!(
                s,
                "| {:<rule_width$} | {:<plugin_width$} | Default | Fixable? |",
                "Rule name", "Source"
            )
            .unwrap();
            writeln!(s, "| {x:-<rule_width$} | {x:-<plugin_width$} | {x:-<7} | {x:-<8} |").unwrap();
        }

        for row in rows {
            let rule_name = row.name;
            let plugin_name = &row.plugin;

            let (enabled_mark, enabled_width) = if include_enabled {
                if enabled.unwrap().contains(&(plugin_name.as_str(), rule_name)) {
                    ("✅", ENABLED - 1)
                } else {
                    ("", ENABLED)
                }
            } else {
                ("", ENABLED)
            };

            let (default, default_width) =
                if row.turned_on_by_default { ("✅", DEFAULT - 1) } else { ("", DEFAULT) };
            let rendered_name = Cow::Borrowed(rule_name);
            // Improved mapping for emoji column alignment, allowing FIX to grow for negative display widths
            let (fix_emoji, fix_emoji_width) =
                Self::calculate_fix_emoji_width(row.autofix.emoji(), FIX);
            if include_enabled {
                writeln!(
                    s,
                    "| {rendered_name:<rule_width$} | {plugin_name:<plugin_width$} | {default:<default_width$} | {enabled_mark:<enabled_width$} | {fix_emoji:<fix_emoji_width$} |"
                )
                .unwrap();
            } else {
                writeln!(
                    s,
                    "| {rendered_name:<rule_width$} | {plugin_name:<plugin_width$} | {default:<default_width$} | {fix_emoji:<fix_emoji_width$} |"
                )
                .unwrap();
            }
        }

        s
    }

    /// Calculate the width adjustment needed for emoji fixability indicators
    #[expect(clippy::cast_sign_loss)]
    fn calculate_fix_emoji_width(emoji: Option<&str>, fix_col_width: usize) -> (&str, usize) {
        emoji.map_or(("", fix_col_width), |emoji| {
            let display_width: isize = match emoji {
                "⚠️🛠️️" => -3,
                "⚠️🛠️️💡" => -2,
                "🛠️" => -1,
                "💡" | "🚧" => 1,
                "" | "🛠️💡" | "⚠️💡" => 0,
                _ => 2,
            };
            let width = if display_width < 0 {
                fix_col_width.saturating_add((-display_width) as usize)
            } else {
                fix_col_width.saturating_sub(display_width as usize)
            };
            (emoji, width)
        })
    }

    /// Renders all the rules in this section as a markdown table.
    pub fn render_markdown_table(&self) -> String {
        self.render_markdown_table_inner(None)
    }

    pub fn render_markdown_table_cli(&self, enabled: &FxHashSet<(&str, &str)>) -> String {
        self.render_markdown_table_inner(Some(enabled))
    }
}

#[cfg(test)]
mod test {
    use std::sync::OnceLock;

    use markdown::{Options, to_html_with_options};

    use super::*;

    static TABLE: OnceLock<RuleTable> = OnceLock::new();

    fn table() -> &'static RuleTable {
        TABLE.get_or_init(RuleTable::default)
    }

    #[test]
    fn test_documentation_table() {
        let options = Options::gfm();
        for section in &table().sections {
            let rendered = section.render_markdown_table();
            assert!(!rendered.contains("Enabled?"));
            let html = to_html_with_options(&rendered, &options).unwrap();
            assert!(html.contains("<table>"));
            assert!(!html.contains("<a "));
            assert_eq!(html.matches("<tr>").count(), section.rows.len() + 1);
        }
    }

    #[test]
    fn test_table_cli_enabled_column() {
        for section in &table().sections {
            let first = &section.rows[0];
            let mut enabled = FxHashSet::default();
            enabled.insert((first.plugin.as_str(), first.name));

            let rendered = section.render_markdown_table_cli(&enabled);
            let mut lines = rendered.lines();
            let header = lines.nth(2).unwrap();
            let column = header.split('|').position(|cell| cell.trim() == "Enabled?").unwrap();
            let mut rows = lines.skip(1);
            for (index, rule) in section.rows.iter().enumerate() {
                let row = rows.next().unwrap();
                let mark = row.split('|').nth(column).unwrap().trim();
                assert_eq!(mark, if index == 0 { "✅" } else { "" }, "{}", rule.name);
            }
            assert!(rows.next().is_none());
        }
    }
}
