use infinity_provider_protocol::message::{
    AssistantContent, Image, ImageMediaType, ImageSource, Reasoning, ReasoningContent, Text,
    ToolCall, ToolFunction, ToolResult, ToolResultContent, UserContent,
};
use rap_protocol::{DiffContent, DisplaySegment, ImageContent, ThreadId, ToolCallId};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::InfinityMessage;

#[derive(Serialize, Deserialize)]
#[serde(remote = "InfinityMessage")]
pub(super) enum BinaryInfinityMessage {
    User {
        #[serde(with = "BinaryUserContent")]
        content: UserContent,
    },
    Assistant {
        #[serde(with = "BinaryAssistantContent")]
        content: AssistantContent,
    },
    ToolCall {
        #[serde(with = "BinaryToolCall")]
        call: ToolCall,
        display_as: Option<String>,
    },
    ToolResult {
        #[serde(with = "BinaryToolResult")]
        result: ToolResult,
        #[serde(with = "crate::message::binary")]
        display_segments: Option<Vec<DisplaySegment>>,
    },
    SubscriptionEvent {
        #[serde(with = "crate::message::binary")]
        result: Box<ToolResult>,
        tool_call_id: ToolCallId,
        child_thread_id: Option<ThreadId>,
        #[serde(with = "crate::message::binary")]
        invocation: Option<Box<ToolCall>>,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "UserContent")]
enum BinaryUserContent {
    Text(Text),
    ToolResult(#[serde(with = "BinaryToolResult")] ToolResult),
    Image(#[serde(with = "BinaryImage")] Image),
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "AssistantContent")]
enum BinaryAssistantContent {
    Text(Text),
    ToolCall(#[serde(with = "BinaryToolCall")] ToolCall),
    Reasoning(#[serde(with = "BinaryReasoning")] Reasoning),
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "ToolCall")]
struct BinaryToolCall {
    id: String,
    call_id: Option<String>,
    #[serde(with = "BinaryToolFunction")]
    function: ToolFunction,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "ToolFunction")]
struct BinaryToolFunction {
    name: String,
    #[serde(with = "json_value")]
    arguments: serde_json::Value,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "ToolResult")]
struct BinaryToolResult {
    id: String,
    call_id: Option<String>,
    #[serde(with = "crate::message::binary")]
    content: Vec<ToolResultContent>,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "ToolResultContent")]
enum BinaryToolResultContent {
    Text(Text),
    Image(#[serde(with = "BinaryImage")] Image),
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Reasoning")]
struct BinaryReasoning {
    id: Option<String>,
    #[serde(with = "crate::message::binary")]
    content: Vec<ReasoningContent>,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "ReasoningContent")]
enum BinaryReasoningContent {
    Text {
        text: String,
        signature: Option<String>,
    },
    Encrypted(String),
    Redacted {
        data: String,
    },
    Summary(String),
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Image")]
struct BinaryImage {
    #[serde(with = "BinaryImageSource")]
    data: ImageSource,
    media_type: Option<ImageMediaType>,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "ImageSource")]
enum BinaryImageSource {
    Url(String),
    Base64(String),
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "DisplaySegment")]
enum BinaryDisplaySegment {
    Text(String),
    Diff(DiffContent),
    Image(ImageContent),
}

// Container adapters apply the binary mirrors without cloning message payloads.
pub(super) trait Binary: Sized {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error>;
    fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error>;
}

macro_rules! binary {
    ($ty:ty, $mirror:ident) => {
        impl Binary for $ty {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                $mirror::serialize(self, serializer)
            }

            fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                $mirror::deserialize(deserializer)
            }
        }
    };
}

binary!(ToolCall, BinaryToolCall);
binary!(ToolResult, BinaryToolResult);
binary!(ToolResultContent, BinaryToolResultContent);
binary!(ReasoningContent, BinaryReasoningContent);
binary!(DisplaySegment, BinaryDisplaySegment);

struct Ref<'a, T>(&'a T);

impl<T: Binary> Serialize for Ref<'_, T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        T::serialize(self.0, serializer)
    }
}

struct Owned<T>(T);

impl<'de, T: Binary> Deserialize<'de> for Owned<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        T::deserialize(deserializer).map(Self)
    }
}

impl<T: Binary> Binary for Vec<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.iter().map(Ref))
    }

    fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Vec::<Owned<T>>::deserialize(deserializer)
            .map(|values| values.into_iter().map(|value| value.0).collect())
    }
}

impl<T: Binary> Binary for Option<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Some(value) => serializer.serialize_some(&Ref(value)),
            None => serializer.serialize_none(),
        }
    }

    fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Option::<Owned<T>>::deserialize(deserializer).map(|value| value.map(|value| value.0))
    }
}

impl<T: Binary> Binary for Box<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        T::serialize(self, serializer)
    }

    fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        T::deserialize(deserializer).map(Box::new)
    }
}

pub(super) fn serialize<T: Binary, S: Serializer>(
    value: &T,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    T::serialize(value, serializer)
}

pub(super) fn deserialize<'de, T: Binary, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<T, D::Error> {
    T::deserialize(deserializer)
}

// Only arbitrary tool arguments need a self-describing representation.
mod json_value {
    use serde::{
        Deserialize, Deserializer, Serialize, Serializer, de::Error as _, ser::Error as _,
    };
    use serde_json::Value;

    pub(super) fn serialize<S: Serializer>(
        value: &Value,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serde_json::to_string(value)
            .map_err(S::Error::custom)?
            .serialize(serializer)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Value, D::Error> {
        let json = String::deserialize(deserializer)?;
        serde_json::from_str(&json).map_err(D::Error::custom)
    }
}
