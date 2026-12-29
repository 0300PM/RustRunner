import type { LanguageId } from "./api";

export interface LanguageInfo {
  id: LanguageId;
  name: string;
  extension: string;
  monaco: string;
  template: string;
}

export const LANGUAGES: LanguageInfo[] = [
  {
    id: "rust",
    name: "Rust",
    extension: "rs",
    monaco: "rust",
    template: `fn main() {\n    println!("Hello, RustRunner!");\n}\n`,
  },
  {
    id: "c",
    name: "C",
    extension: "c",
    monaco: "c",
    template: `#include <stdio.h>\n\nint main(void) {\n    printf("Hello, RustRunner!\\n");\n    return 0;\n}\n`,
  },
  {
    id: "cpp",
    name: "C++",
    extension: "cpp",
    monaco: "cpp",
    template: `#include <iostream>\n\nint main() {\n    std::cout << "Hello, RustRunner!" << std::endl;\n    return 0;\n}\n`,
  },
  {
    id: "python",
    name: "Python",
    extension: "py",
    monaco: "python",
    template: `print("Hello, RustRunner!")\n`,
  },
  {
    id: "javascript",
    name: "JavaScript",
    extension: "js",
    monaco: "javascript",
    template: `console.log("Hello, RustRunner!");\n`,
  },
  {
    id: "typescript",
    name: "TypeScript",
    extension: "ts",
    monaco: "typescript",
    template: `const message: string = "Hello, RustRunner!";\nconsole.log(message);\n`,
  },
  {
    id: "java",
    name: "Java",
    extension: "java",
    monaco: "java",
    template: `public class Main {\n    public static void main(String[] args) {\n        System.out.println("Hello, RustRunner!");\n    }\n}\n`,
  },
  {
    id: "go",
    name: "Go",
    extension: "go",
    monaco: "go",
    template: `package main\n\nimport "fmt"\n\nfunc main() {\n    fmt.Println("Hello, RustRunner!")\n}\n`,
  },
  {
    id: "csharp",
    name: "C#",
    extension: "cs",
    monaco: "csharp",
    template: `using System;\n\nclass Program {\n    static void Main() {\n        Console.WriteLine("Hello, RustRunner!");\n    }\n}\n`,
  },
  {
    id: "kotlin",
    name: "Kotlin",
    extension: "kt",
    monaco: "kotlin",
    template: `fun main() {\n    println("Hello, RustRunner!")\n}\n`,
  },
  {
    id: "php",
    name: "PHP",
    extension: "php",
    monaco: "php",
    template: `<?php\necho "Hello, RustRunner!\\n";\n`,
  },
  {
    id: "ruby",
    name: "Ruby",
    extension: "rb",
    monaco: "ruby",
    template: `puts "Hello, RustRunner!"\n`,
  },
  {
    id: "lua",
    name: "Lua",
    extension: "lua",
    monaco: "lua",
    template: `print("Hello, RustRunner!")\n`,
  },
  {
    id: "bash",
    name: "Bash",
    extension: "sh",
    monaco: "shell",
    template: `#!/usr/bin/env bash\necho "Hello, RustRunner!"\n`,
  },
  {
    id: "powershell",
    name: "PowerShell",
    extension: "ps1",
    monaco: "powershell",
    template: `Write-Output "Hello, RustRunner!"\n`,
  },
  {
    id: "swift",
    name: "Swift",
    extension: "swift",
    monaco: "swift",
    template: `print("Hello, RustRunner!")\n`,
  },
  {
    id: "zig",
    name: "Zig",
    extension: "zig",
    monaco: "zig",
    template: `const std = @import("std");\n\npub fn main() void {\n    std.debug.print("Hello, RustRunner!\\n", .{});\n}\n`,
  },
];

export function languageInfo(id: LanguageId): LanguageInfo {
  return LANGUAGES.find((l) => l.id === id) ?? LANGUAGES[3];
}

export function languageById(id: string): LanguageInfo | undefined {
  return LANGUAGES.find((l) => l.id === id);
}
