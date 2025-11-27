#[macro_export]
macro_rules! scoped_struct {
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident {
            $(
                $fvis:vis $field:ident : $ty:ty
            ),* $(,)?
        }
    ) => {
        $(#[$meta])*
        $vis struct $name {
            $(
                $fvis $field: $ty,
            )*
        }
    };

    // convenience form: if you omit per-field visibility,
    // the struct's visibility is applied to all fields
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident {
            $(
                $field:ident : $ty:ty
            ),* $(,)?
        }
    ) => {
        scoped_struct! {
            $(#[$meta])*
            $vis struct $name {
                $(
                    $vis $field : $ty
                ),*
            }
        }
    };
}

#[macro_export]
macro_rules! send_or_error {
    ($sender:expr, $msg:expr, $($arg:tt)+) => {
        if let Err(e) = $sender.send($msg) {
            eprintln!(
                "{}: {:?}",
                format!($($arg)+),
                e
            );
        }
    };

    ($sender:expr, $msg:expr) => {
        if let Err(e) = $sender.send($msg) {
            eprintln!(
                "Channel send error: {:?}",
                e
            );
        }
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! define_service {
    (
        $(#[$meta:meta])*
        $ServiceName:ident {
            $(
                $(#[$cmd_meta:meta])*
                $CommandVariant:ident($( $arg:ident : $ty:ty ),* $(,)? ) -> $response:ty
            ),* $(,)?
        }
    ) => {
        paste::paste! {
            $(#[$meta])*
            pub enum [<$ServiceName Command>] {
                $(
                    $CommandVariant(
                        $($ty,)*
                        flume::Sender<define_service!(@response_type $(#[$cmd_meta])* => $response)>
                    ),
                )*
            }

            #[derive(Debug, Clone)]
            pub struct [<$ServiceName Api>] {
                pub commands: (
                    flume::Sender<[<$ServiceName Command>]>,
                    flume::Receiver<[<$ServiceName Command>]>,
                ),
            }

            impl [<$ServiceName Api>] {
                pub fn new() -> Self {
                    Self {
                        commands: flume::unbounded(),
                    }
                }

                $(
                    pub fn [<$CommandVariant:snake>](
                        &self,
                        $($arg: $ty,)*
                        responder: flume::Sender<define_service!(@response_type $(#[$cmd_meta])* => $response)>
                    ) -> Result<(), crate::Error> {
                        self.commands.0.send(
                            [<$ServiceName Command>]::$CommandVariant(
                                $($arg,)*
                                responder
                            )
                        )?;
                        Ok(())
                    }
                )*
            }

            impl Default for [<$ServiceName Api>] {
                fn default() -> Self {
                    Self::new()
                }
            }
        }
    };

    (@response_type #[doc = "fails"] $(#[$rest:meta])* => $response:ty) => {
        Result<$response, crate::Error>
    };
    (@response_type $(#[$other:meta])* => $response:ty) => {
        $response
    };

    (@return_type #[doc = "fails"] $(#[$rest:meta])* => $response:ty) => {
        $response
    };
    (@return_type $(#[$other:meta])* => $response:ty) => {
        $response
    };

    (@handle_response #[doc = "fails"] $(#[$rest:meta])* => $response:ident) => {
        $response
    };
    (@handle_response $(#[$other:meta])* => $response:ident) => {
        Ok($response)
    };
}

/// Generates a struct with optional callback fields and setter methods for each.
///
/// # Example
/// ```ignore
/// callback_struct! {
///     pub struct NavEventHandlers {
///         on_navigate: Fn(&NavURI, &AppWindow),
///         on_leave: Fn(&NavURI, &AppWindow),
///         allow_navigate: Fn(&NavURI, &AppWindow) -> bool,
///     }
/// }
/// ```
///
/// This generates:
/// - A struct with `Option<Box<dyn ...>>` fields
/// - A `new()` constructor with all fields set to `None`
/// - Setter methods like `on_navigate(&mut self, f: impl Fn(...) + 'static) -> &mut Self`
#[macro_export]
macro_rules! callback_struct {
    (
        $(#[$meta:meta])*
        $name:ident {
            $(
                $(#[$field_meta:meta])*
                $field:ident : Fn($($arg:ty),* $(,)?) $(-> $ret:ty)?
            ),* $(,)?
        }
    ) => {
        $(#[$meta])*
        pub struct $name {
            $(
                $(#[$field_meta])*
                pub(super) $field: Option<Box<dyn Fn($($arg),*) $(-> $ret)?>>,
            )*
        }

        impl $name {
            pub fn new() -> Self {
                Self {
                    $(
                        $field: None,
                    )*
                }
            }

            $(
                pub fn $field<F>(&mut self, f: F) -> &mut Self
                where
                    F: Fn($($arg),*) $(-> $ret)? + 'static,
                {
                    self.$field = Some(Box::new(f));
                    self
                }
            )*
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }
    };
}
