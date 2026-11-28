use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Hash, Clone, Serialize, Deserialize)]
pub struct LanguageModelRequestTool {
    pub name: String,
    pub description: String,
    pub input: LanguageModelRequestToolInput,
}

impl LanguageModelRequestTool {
    pub fn function(
        name: String,
        description: String,
        input_schema: serde_json::Value,
        use_input_streaming: bool,
    ) -> Self {
        Self {
            name,
            description,
            input: LanguageModelRequestToolInput::Function {
                input_schema,
                use_input_streaming,
            },
        }
    }
}

#[derive(Debug, PartialEq, Hash, Clone, Serialize, Deserialize)]
pub enum LanguageModelRequestToolInput {
    Function {
        input_schema: serde_json::Value,
        use_input_streaming: bool,
    },
    Custom {
        format: Option<LanguageModelCustomToolFormat>,
    },
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Serialize, Deserialize)]
pub enum LanguageModelCustomToolFormat {
    Text,
    Grammar {
        syntax: LanguageModelCustomToolGrammarSyntax,
        definition: String,
    },
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LanguageModelCustomToolGrammarSyntax {
    Lark,
    Regex,
}
