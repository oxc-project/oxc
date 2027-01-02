//! The attributes whose values hold Tailwind classes, from `sortTailwindcss`'s list,
//! as prettier-plugin-tailwindcss reads its `tailwindAttributes` per parser (`createMatcher`).

use oxc_allocator::{Allocator, ArenaVec};

use crate::HtmlishVariant;

/// Astro's attribute whose value holds classes when it is an expression (`class:list={…}`), as prettier-plugin-tailwindcss reads it.
pub const ASTRO_CLASS_LIST: &str = "class:list";

pub struct TailwindAttributes<'a> {
    /// The names whose values are classes: `class` and each listed one;
    /// in Vue a listed binding (`:a`, `v-bind:a`) names its attribute (`a`), in Angular one in brackets (`[a]`) too.
    names: ArenaVec<'a, &'a str>,
    /// Vue: the directives listed as written (`v-a`), whose values are JS.
    directives: ArenaVec<'a, &'a str>,
    /// A name whose value holds classes only when bound: Angular's `ngClass` (`[ngClass]`),
    /// Astro's `class:list` (`class:list={…}`).
    bound: Option<&'static str>,
}

impl<'a> TailwindAttributes<'a> {
    pub fn new(allocator: &'a Allocator, listed: &[String], variant: HtmlishVariant) -> Self {
        let mut names = ArenaVec::from_iter_in(["class"], &allocator);
        // Astro's are JSX's too, as its `jsx` template's JS reads them.
        // An HTML element's `className` is no class in Astro (it renders as the attribute `classname`), and still sorts:
        // the names are `sortTailwindcss`'s (prettier-plugin-tailwindcss's defaults per parser, and the listed ones), whatever HTML makes of them
        if variant == HtmlishVariant::Astro {
            names.push("className");
        }
        let mut directives = ArenaVec::new_in(&allocator);
        for listed in listed {
            let name = match variant {
                HtmlishVariant::Vue => {
                    listed.strip_prefix(':').or_else(|| listed.strip_prefix("v-bind:"))
                }
                HtmlishVariant::Angular => {
                    listed.strip_prefix('[').and_then(|l| l.strip_suffix(']'))
                }
                HtmlishVariant::Html
                | HtmlishVariant::Xhtml
                | HtmlishVariant::Astro
                | HtmlishVariant::Svelte => None,
            };
            if variant == HtmlishVariant::Vue && name.is_none() && listed.starts_with("v-") {
                directives.push(allocator.alloc_str(listed));
            } else {
                names.push(allocator.alloc_str(name.unwrap_or(listed)));
            }
        }
        let bound = match variant {
            HtmlishVariant::Angular => Some("ngClass"),
            HtmlishVariant::Astro => Some(ASTRO_CLASS_LIST),
            _ => None,
        };
        Self { names, directives, bound }
    }

    /// An attribute named `name` holds classes, as a static one's value or a binding's (Vue's `:a`'s argument).
    pub fn holds(&self, name: &str) -> bool {
        self.names.contains(&name)
    }

    /// A binding to `target` holds classes: every string in it, an Angular one's pipes' arguments included.
    /// Angular's property binding (`[class]`, `[ngClass]`, `bind-class`; apps/oxfmt/DIVERGENCES.md#js-in-angular-tailwind-bind-class),
    /// Astro's expression (`class={…}`, `class:list={…}`), Svelte's (`class={…}`).
    pub fn binds(&self, target: &str) -> bool {
        self.holds(target) || self.bound == Some(target)
    }

    /// A Vue directive named `name` (as written) holds classes.
    pub fn directive(&self, name: &str) -> bool {
        self.directives.contains(&name)
    }
}
