use serde::{Deserialize, Serialize};

use crate::runners::Language;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snippet {
    pub language: String,
    pub title: String,
    pub description: String,
    pub code: String,
}

pub fn snippets_for(language: Language) -> Vec<Snippet> {
    let id = language.id().to_string();
    match language {
        Language::Rust => vec![Snippet {
            language: id,
            title: "Hello world".into(),
            description: "minimalny program".into(),
            code: "fn main() {\n    println!(\"Hello, RustRunner!\");\n}\n".into(),
        }],
        Language::Python => vec![Snippet {
            language: id,
            title: "Hello world".into(),
            description: "minimalny program".into(),
            code: "print(\"Hello, RustRunner!\")\n".into(),
        }],
        Language::Javascript => vec![Snippet {
            language: id,
            title: "Hello world".into(),
            description: "minimalny program".into(),
            code: "console.log(\"Hello, RustRunner!\");\n".into(),
        }],
        Language::Typescript => vec![Snippet {
            language: id,
            title: "Hello world".into(),
            description: "minimalny program".into(),
            code: "const msg: string = \"Hello, RustRunner!\";\nconsole.log(msg);\n".into(),
        }],
        Language::C => vec![Snippet {
            language: id,
            title: "Hello world".into(),
            description: "minimalny program".into(),
            code: "#include <stdio.h>\n\nint main(void) {\n    printf(\"Hello, RustRunner!\\n\");\n    return 0;\n}\n".into(),
        }],
        Language::Cpp => vec![Snippet {
            language: id,
            title: "Hello world".into(),
            description: "minimalny program".into(),
            code: "#include <iostream>\n\nint main() {\n    std::cout << \"Hello, RustRunner!\" << std::endl;\n    return 0;\n}\n".into(),
        }],
        Language::Java => vec![Snippet {
            language: id,
            title: "Hello world".into(),
            description: "minimalny program".into(),
            code: "public class Main {\n    public static void main(String[] args) {\n        System.out.println(\"Hello, RustRunner!\");\n    }\n}\n".into(),
        }],
        Language::Go => vec![Snippet {
            language: id,
            title: "Hello world".into(),
            description: "minimalny program".into(),
            code: "package main\n\nimport \"fmt\"\n\nfunc main() {\n\tfmt.Println(\"Hello, RustRunner!\")\n}\n".into(),
        }],
        Language::Csharp => vec![Snippet {
            language: id,
            title: "Hello world".into(),
            description: "minimalny program".into(),
            code: "using System;\n\nclass Program {\n    static void Main() {\n        Console.WriteLine(\"Hello, RustRunner!\");\n    }\n}\n".into(),
        }],
        Language::Kotlin => vec![Snippet {
            language: id,
            title: "Hello world".into(),
            description: "minimalny program".into(),
            code: "fun main() {\n    println(\"Hello, RustRunner!\")\n}\n".into(),
        }],
        Language::Php => vec![Snippet {
            language: id,
            title: "Hello world".into(),
            description: "minimalny program".into(),
            code: "<?php\necho \"Hello, RustRunner!\\n\";\n".into(),
        }],
        Language::Ruby => vec![Snippet {
            language: id,
            title: "Hello world".into(),
            description: "minimalny program".into(),
            code: "puts \"Hello, RustRunner!\"\n".into(),
        }],
        Language::Lua => vec![Snippet {
            language: id,
            title: "Hello world".into(),
            description: "minimalny program".into(),
            code: "print(\"Hello, RustRunner!\")\n".into(),
        }],
        Language::Bash => vec![Snippet {
            language: id,
            title: "Hello world".into(),
            description: "minimalny program".into(),
            code: "#!/usr/bin/env bash\necho \"Hello, RustRunner!\"\n".into(),
        }],
        Language::Powershell => vec![Snippet {
            language: id,
            title: "Hello world".into(),
            description: "minimalny program".into(),
            code: "Write-Output \"Hello, RustRunner!\"\n".into(),
        }],
        Language::Swift => vec![Snippet {
            language: id,
            title: "Hello world".into(),
            description: "minimalny program".into(),
            code: "print(\"Hello, RustRunner!\")\n".into(),
        }],
        Language::Zig => vec![Snippet {
            language: id,
            title: "Hello world".into(),
            description: "minimalny program".into(),
            code: "const std = @import(\"std\");\n\npub fn main() void {\n    std.debug.print(\"Hello, RustRunner!\\n\", .{});\n}\n".into(),
        }],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runners::Language;

    #[test]
    fn every_language_has_a_snippet() {
        for language in Language::all() {
            let snippets = snippets_for(*language);
            assert!(!snippets.is_empty(), "brak snippetu dla {}", language.id());
            assert!(!snippets[0].code.trim().is_empty());
        }
    }
}
