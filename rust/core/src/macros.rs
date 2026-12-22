/// An enum of API strings that keeps values it does not know.
#[doc(hidden)]
#[macro_export]
macro_rules! string_enum {
    (
        $(#[$meta:meta])*
        pub enum $name:ident { $($variant:ident = $wire:literal,)+ }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum $name {
            $(
                #[doc = concat!("`", $wire, "`")]
                $variant,
            )+
            /// A value this version of the SDK does not know.
            Other(String),
        }

        impl $name {
            /// The value as the API writes it.
            pub fn as_str(&self) -> &str {
                match self {
                    $(Self::$variant => $wire,)+
                    Self::Other(value) => value,
                }
            }
        }

        impl From<&str> for $name {
            fn from(value: &str) -> Self {
                match value {
                    $($wire => Self::$variant,)+
                    other => Self::Other(other.to_owned()),
                }
            }
        }

        impl From<String> for $name {
            fn from(value: String) -> Self {
                Self::from(value.as_str())
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl ::serde::Serialize for $name {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $name {
            fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                <String as ::serde::Deserialize>::deserialize(deserializer).map(Self::from)
            }
        }
    };
}

/// A request struct: `new` takes the required fields, the others have setters.
///
/// `into` setters take anything that converts into the type, `optional` setters take the type itself,
/// `local` fields are not sent. A struct without a `required` block implements `Default`.
#[doc(hidden)]
#[macro_export]
macro_rules! params {
    (
        $(#[$meta:meta])*
        pub struct $name:ident {
            required { $($(#[$rm:meta])* $r:ident : $rt:ty $(= $rw:literal)?,)+ }
            $(into { $($(#[$im:meta])* $i:ident : $it:ty $(= $iw:literal)?,)* })?
            $(optional { $($(#[$om:meta])* $o:ident : $ot:ty $(= $ow:literal)?,)* })?
            $(local { $($(#[$lm:meta])* $l:ident : $lt:ty,)* })?
        }
    ) => {
        #[derive(Debug, Clone, PartialEq, ::serde::Serialize)]
        $(#[$meta])*
        #[non_exhaustive]
        pub struct $name {
            $($(#[$rm])* $(#[serde(rename = $rw)])? pub $r: $rt,)+
            $($(
                $(#[$im])* $(#[serde(rename = $iw)])?
                #[serde(skip_serializing_if = "Option::is_none")]
                pub $i: Option<$it>,
            )*)?
            $($(
                $(#[$om])* $(#[serde(rename = $ow)])?
                #[serde(skip_serializing_if = "Option::is_none")]
                pub $o: Option<$ot>,
            )*)?
            $($($(#[$lm])* #[serde(skip)] pub $l: Option<$lt>,)*)?
        }

        impl $name {
            /// Creates it from the required fields.
            pub fn new($($r: impl Into<$rt>),+) -> Self {
                Self {
                    $($r: $r.into(),)+
                    $($($i: None,)*)?
                    $($($o: None,)*)?
                    $($($l: None,)*)?
                }
            }
        }

        $crate::params!(@setters $name
            [$($($(#[$im])* $i: $it,)*)? $($($(#[$lm])* $l: $lt,)*)?]
            [$($($(#[$om])* $o: $ot,)*)?]
        );
    };
    (
        $(#[$meta:meta])*
        pub struct $name:ident {
            $(into { $($(#[$im:meta])* $i:ident : $it:ty $(= $iw:literal)?,)* })?
            $(optional { $($(#[$om:meta])* $o:ident : $ot:ty $(= $ow:literal)?,)* })?
            $(local { $($(#[$lm:meta])* $l:ident : $lt:ty,)* })?
        }
    ) => {
        #[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize)]
        $(#[$meta])*
        #[non_exhaustive]
        pub struct $name {
            $($(
                $(#[$im])* $(#[serde(rename = $iw)])?
                #[serde(skip_serializing_if = "Option::is_none")]
                pub $i: Option<$it>,
            )*)?
            $($(
                $(#[$om])* $(#[serde(rename = $ow)])?
                #[serde(skip_serializing_if = "Option::is_none")]
                pub $o: Option<$ot>,
            )*)?
            $($($(#[$lm])* #[serde(skip)] pub $l: Option<$lt>,)*)?
        }

        $crate::params!(@setters $name
            [$($($(#[$im])* $i: $it,)*)? $($($(#[$lm])* $l: $lt,)*)?]
            [$($($(#[$om])* $o: $ot,)*)?]
        );
    };
    (@setters $name:ident
        [$($(#[$im:meta])* $i:ident : $it:ty,)*]
        [$($(#[$om:meta])* $o:ident : $ot:ty,)*]
    ) => {
        impl $name {
            $(
                $(#[$im])*
                pub fn $i(mut self, value: impl Into<$it>) -> Self {
                    self.$i = Some(value.into());
                    self
                }
            )*
            $(
                $(#[$om])*
                pub fn $o(mut self, value: $ot) -> Self {
                    self.$o = Some(value);
                    self
                }
            )*
        }
    };
}

/// The setters every client builder has. Use inside `impl Builder`, with a field `options: Options`.
#[doc(hidden)]
#[macro_export]
macro_rules! builder_setters {
    () => {
        /// The API key. Without it, the environment variable of the service is used.
        pub fn api_key(mut self, key: impl Into<String>) -> Self {
            self.options.api_key = Some(key.into());
            self
        }

        /// Another server address, for example in tests.
        pub fn base_url(mut self, url: impl Into<String>) -> Self {
            self.options.base_url = Some(url.into());
            self
        }

        /// Time limit of one attempt. Default 30 seconds.
        pub fn timeout(mut self, timeout: std::time::Duration) -> Self {
            self.options.timeout = Some(timeout);
            self
        }

        /// How often a safe request is tried again. Default 2.
        pub fn max_retries(mut self, retries: u32) -> Self {
            self.options.max_retries = Some(retries);
            self
        }

        /// Another HTTP client, for example with a proxy.
        pub fn http_client(mut self, client: $crate::reqwest::Client) -> Self {
            self.options.http_client = Some(client);
            self
        }
    };
}
