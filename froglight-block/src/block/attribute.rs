//! The [`BlockAttribute`] and [`BlockAttributeBundle`] traits.

use core::{any::TypeId, num::NonZeroU16};

use crate::{
    prelude::{BlockType, BlockVersion},
    state::RelativeStateId,
};

/// Data and functions that define a block's attributes.
#[derive(Clone, Copy)]
pub struct BlockAttributes {
    states: NonZeroU16,
    attributes: &'static [(&'static str, TypeId)],
    get_attr: fn(state: u16, attr: &str) -> Option<&'static str>,
    set_attr: fn(state: u16, attr: &str, value: &str) -> Option<(u16, &'static str)>,
}

impl BlockAttributes {
    /// Create a new [`BlockAttributes`] for a given [`BlockType`].
    #[must_use]
    pub const fn new<B: BlockType<V>, V: BlockVersion>() -> Self {
        Self {
            states: B::Attributes::TOTAL,
            attributes: B::ATTRDATA,
            get_attr: Self::get_attr::<B, V>,
            set_attr: Self::set_attr::<B, V>,
        }
    }

    #[expect(clippy::cast_possible_truncation, reason = "There can't be that many states")]
    fn get_attr<B: BlockType<V>, V: BlockVersion>(state: u16, name: &str) -> Option<&'static str> {
        if state < B::Attributes::TOTAL.get() {
            let attributes = B::Attributes::from_set_index(state)?;
            let index = B::ATTRDATA.iter().position(|&(attr, _)| attr == name)?;
            attributes.get_attr_str(index as u16)
        } else {
            None
        }
    }

    #[expect(clippy::cast_possible_truncation, reason = "There can't be that many states")]
    fn set_attr<B: BlockType<V>, V: BlockVersion>(
        state: u16,
        name: &str,
        value: &str,
    ) -> Option<(u16, &'static str)> {
        if state < B::Attributes::TOTAL.get() {
            let mut attributes = B::Attributes::from_set_index(state)?;
            let index = B::ATTRDATA.iter().position(|&(attr, _)| attr == name)?;
            let old_value = attributes.set_attr_str(index as u16, value)?;
            let new_state = attributes.to_set_index();
            Some((new_state, old_value))
        } else {
            None
        }
    }

    /// Get the number of states for this block type.
    #[inline]
    #[must_use]
    pub const fn states(&self) -> u16 { self.states.get() }

    /// Get the attribute data for this block type.
    ///
    /// Returns a list of `(attribute_name, attribute_type)` pairs.
    #[inline]
    #[must_use]
    pub const fn attribute_list(&self) -> &'static [(&'static str, TypeId)] { self.attributes }

    /// Get the value of an attribute for the given state.
    #[inline]
    #[must_use]
    pub fn get_attribute(
        &self,
        block_state: RelativeStateId,
        attribute_name: &str,
    ) -> Option<&'static str> {
        (self.get_attr)(block_state.into_inner(), attribute_name)
    }

    /// Set the value of an attribute for the given state.
    ///
    /// Returns the new state and the previous value as a string.
    #[inline]
    #[must_use]
    pub fn set_attribute(
        &self,
        block_state: RelativeStateId,
        attribute_name: &str,
        attribute_value: &str,
    ) -> Option<(RelativeStateId, &'static str)> {
        (self.set_attr)(block_state.into_inner(), attribute_name, attribute_value)
            .map(|(state, value)| (RelativeStateId::new(state), value))
    }
}

// -------------------------------------------------------------------------------------------------

/// A block attribute.
pub trait BlockAttribute: Copy + Eq + Sized + 'static {
    /// The possible states for this attribute, in order.
    const STATES: &'static [(&'static str, Self)];

    /// Get the name of this attribute state.
    fn to_name(&self) -> &'static str {
        if let Some(name) =
            Self::STATES.iter().find_map(|(n, attr)| if attr == self { Some(*n) } else { None })
        {
            name
        } else {
            unreachable!("BlockAttr state is missing from STATES!");
        }
    }

    /// Get the attribute state from its name.
    ///
    /// Returns `None` if no state with the given name exists.
    fn from_name(name: &str) -> Option<Self> {
        Self::STATES.iter().find_map(|(n, attr)| if *n == name { Some(*attr) } else { None })
    }

    /// Get the index of this attribute state.
    #[expect(clippy::cast_possible_truncation, reason = "There can't be that many states")]
    fn to_index(&self) -> u16 {
        if let Some(index) = Self::STATES.iter().position(|(_, attr)| attr == self) {
            index as u16
        } else {
            unreachable!("BlockAttr state is missing from STATES!")
        }
    }

    /// Get the attribute state from its index.
    ///
    /// Returns `None` if no state with the given index exists.
    fn from_index(index: u16) -> Option<Self> {
        Self::STATES.get(index as usize).map(|(_, attr)| *attr)
    }
}

// -------------------------------------------------------------------------------------------------

pub(crate) use sealed::BlockAttributeBundle;

pub(crate) mod sealed {
    #[allow(clippy::wildcard_imports, reason = "Reimports")]
    use super::*;

    /// A bundle of block attributes.
    pub trait BlockAttributeBundle: Sized + 'static {
        /// The number of attributes in this set.
        const SIZE: NonZeroU16;
        /// The total number of possible states.
        const TOTAL: NonZeroU16;

        /// Get the index of this attribute set.
        fn to_set_index(&self) -> u16;
        /// Get the attribute set from its index.
        fn from_set_index(index: u16) -> Option<Self>;

        /// Get the value of a specific attribute.
        fn get_attr<A: BlockAttribute>(&self) -> Option<A>;
        /// Set the value of a specific attribute.
        fn set_attr<A: BlockAttribute>(&mut self, attr: A) -> Option<A>;

        /// Get the name of an attribute by its index in the set.
        fn get_attr_str(&self, index: u16) -> Option<&'static str>;
        /// Set the value of an attribute by its index in the set.
        fn set_attr_str(&mut self, index: u16, value: &str) -> Option<&'static str>;
    }
}

impl BlockAttributeBundle for () {
    const SIZE: NonZeroU16 = NonZeroU16::new(1).unwrap();
    const TOTAL: NonZeroU16 = NonZeroU16::new(1).unwrap();

    fn to_set_index(&self) -> u16 { 0 }

    fn from_set_index(index: u16) -> Option<Self> { (index == 0).then_some(()) }

    fn get_attr<A: BlockAttribute>(&self) -> Option<A> {
        if TypeId::of::<A>() == TypeId::of::<()>() { A::from_index(0) } else { None }
    }

    fn set_attr<A: BlockAttribute>(&mut self, _: A) -> Option<A> { self.get_attr::<A>() }

    fn get_attr_str(&self, _: u16) -> Option<&'static str> { None }

    fn set_attr_str(&mut self, _: u16, _: &str) -> Option<&'static str> { None }
}

impl<T0: BlockAttribute> BlockAttributeBundle for T0 {
    const SIZE: NonZeroU16 = NonZeroU16::new(1).unwrap();
    #[expect(clippy::cast_possible_truncation, reason = "There can't be that many states")]
    const TOTAL: NonZeroU16 = NonZeroU16::new(T0::STATES.len() as u16).unwrap();

    fn to_set_index(&self) -> u16 { self.to_index() }

    fn from_set_index(index: u16) -> Option<Self> { Self::from_index(index) }

    fn get_attr<A: BlockAttribute>(&self) -> Option<A> {
        if TypeId::of::<Self>() == TypeId::of::<A>() {
            A::from_index(self.to_index())
        } else {
            None
        }
    }

    fn set_attr<A: BlockAttribute>(&mut self, attr: A) -> Option<A> {
        if TypeId::of::<Self>() == TypeId::of::<A>()
            && let Some(new) = Self::from_index(attr.to_index())
            && let Some(old) = A::from_index(self.to_index())
        {
            *self = new;
            Some(old)
        } else {
            None
        }
    }

    fn get_attr_str(&self, index: u16) -> Option<&'static str> {
        (index == 0).then(|| self.to_name())
    }

    fn set_attr_str(&mut self, index: u16, name: &str) -> Option<&'static str> {
        if index == 0
            && let Some(new) = Self::from_name(name)
        {
            let old = self.to_name();
            *self = new;
            Some(old)
        } else {
            None
        }
    }
}

impl<T0: BlockAttributeBundle> BlockAttributeBundle for (T0,) {
    const SIZE: NonZeroU16 = NonZeroU16::new(1).unwrap();
    const TOTAL: NonZeroU16 = T0::TOTAL;

    #[inline]
    fn to_set_index(&self) -> u16 { self.0.to_set_index() }

    #[inline]
    fn from_set_index(index: u16) -> Option<Self> { T0::from_set_index(index).map(|t0| (t0,)) }

    #[inline]
    fn get_attr<A: BlockAttribute>(&self) -> Option<A> { self.0.get_attr() }

    #[inline]
    fn set_attr<A: BlockAttribute>(&mut self, attr: A) -> Option<A> { self.0.set_attr::<A>(attr) }

    #[inline]
    fn get_attr_str(&self, index: u16) -> Option<&'static str> { self.0.get_attr_str(index) }

    #[inline]
    fn set_attr_str(&mut self, index: u16, value: &str) -> Option<&'static str> {
        self.0.set_attr_str(index, value)
    }
}

// -------------------------------------------------------------------------------------------------

macro_rules! implement {
    (@count $token:tt, $($rest:tt)*) => {
        1 + implement!(@count $($rest)*)
    };
    (@count $token:tt) => {
        1
    };

    ($($T:ident),*) => {
        #[allow(non_snake_case, unused_assignments, reason = "Macro expansion")]
        #[allow(clippy::cast_possible_truncation, reason = "There can't be that many states")]
        impl<$($T: BlockAttribute),*> BlockAttributeBundle for ($($T,)*) {
            const SIZE: NonZeroU16 = NonZeroU16::new(0 + implement!(@count $($T),*)).unwrap();
            const TOTAL: NonZeroU16 = NonZeroU16::new(1 $( * $T::STATES.len() as u16 )*).unwrap();

            fn to_set_index(&self) -> u16 {
                let ($($T),*) = self;
                let mut index = 0;
                let mut multiplier = 1;
                $(
                    index += $T.to_index() * multiplier;
                    multiplier *= $T::STATES.len() as u16;
                )*
                index
            }

            fn from_set_index(index: u16) -> Option<Self> {
                if index < Self::TOTAL.get() {
                    let mut rem = index;

                    $(
                        let $T = {
                            let len = $T::STATES.len() as u16;
                            let attr_index = rem % len;
                            rem /= len;
                            $T::from_index(attr_index)?
                        };
                    )*

                    Some( ($($T,)*) )
                } else {
                    None
                }
            }

            #[inline]
            fn get_attr<A: BlockAttribute>(&self) -> Option<A> {
                let ($($T),*) = self;
                $(
                    if TypeId::of::<A>() == TypeId::of::<$T>() {
                        return A::from_index($T.to_index());
                    }
                )*
                None
            }

            #[inline]
            fn set_attr<A: BlockAttribute>(&mut self, attr: A) -> Option<A> {
                let ($($T),*) = self;
                $(
                    if TypeId::of::<A>() == TypeId::of::<$T>() {
                        let old = A::from_index($T.to_index())?;
                        let new = $T::from_index(attr.to_index())?;
                        *$T = new;
                        return Some(old);
                    }
                )*
                None
            }

            #[inline]
            fn get_attr_str(&self, mut index: u16) -> Option<&'static str> {
                let ($($T),*) = self;
                $(
                    if index == 0 {
                        return Some($T.to_name());
                    }
                    index = index.saturating_sub(1);
                )*
                None
            }

            #[inline]
            fn set_attr_str(&mut self, mut index: u16, value: &str) -> Option<&'static str> {
                let ($($T),*) = self;
                $(
                    if index == 0 {
                        let old_name = $T.to_name();
                        let new_attr = $T::from_name(value)?;
                        *$T = new_attr;
                        return Some(old_name);
                    }
                    index = index.saturating_sub(1);
                )*
                None
            }
        }
    };
}

froglight_platform::crates::variadics_please::all_tuples!(implement, 2, 10, T);
