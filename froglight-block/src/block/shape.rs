use alloc::{borrow::Cow, vec::Vec};
use core::ops::Add;

use froglight_platform::crates::glam::DVec3;

/// Using larger epsilon to match original behavior.
const EPSILON: f64 = 1e-7;

/// The shape of a block, defined as zero or more [`BlockAabb`]s.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockShape<'a>(Cow<'a, [BlockAabb]>);

impl<'a> BlockShape<'a> {
    /// An empty block.
    pub const EMPTY: Self = BlockShape(Cow::Borrowed(&[]));
    /// A full block.
    pub const FULL: Self = BlockShape(Cow::Borrowed(&[BlockAabb::FULL]));

    /// Creates a new [`BlockShape`] from the given set of [`BlockAabb`]s.
    #[inline]
    #[must_use]
    pub const fn new(aabbs: &'a [BlockAabb]) -> Self { BlockShape(Cow::Borrowed(aabbs)) }

    /// Returns `true` if the given point is contained within the
    /// [`BlockShape`].
    #[must_use]
    pub const fn contains(&self, point: DVec3) -> bool {
        let mut index = 0;
        while index < self.as_slice().len() {
            let aabb = self.as_slice()[index];

            if point.x >= aabb.min.x
                && point.x <= aabb.max.x
                && point.y >= aabb.min.y
                && point.y <= aabb.max.y
                && point.z >= aabb.min.z
                && point.z <= aabb.max.z
            {
                return true;
            }

            index += 1;
        }
        false
    }

    /// Returns `true` if the block shape is empty (i.e., has no AABBs).
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        let mut index = 0;
        while index < self.as_slice().len() {
            let aabb = &self.as_slice()[index];
            if !aabb.is_empty() {
                return false;
            }
            index += 1;
        }
        true
    }

    /// Returns a new [`BlockShape`] that borrows the contents of this
    /// [`BlockShape`].
    #[inline]
    #[must_use]
    pub const fn reborrow(&self) -> BlockShape<'_> { BlockShape(Cow::Borrowed(self.as_slice())) }

    /// Returns the block's [`BlockAabb`]s as a slice.
    #[inline]
    #[must_use]
    pub const fn as_slice(&self) -> &[BlockAabb] {
        match self.0 {
            Cow::Borrowed(slice) => slice,
            Cow::Owned(ref vec) => vec.as_slice(),
        }
    }

    /// Adds a [`BlockAabb`] to the [`BlockShape`].
    pub fn push(&mut self, aabb: BlockAabb) {
        match self.0 {
            Cow::Borrowed(slice) => {
                let mut vec = slice.to_vec();
                vec.push(aabb);
                self.0 = Cow::Owned(vec);
            }
            Cow::Owned(ref mut vec) => {
                vec.push(aabb);
            }
        }
    }

    /// Combine this [`BlockShape`] with another.
    #[must_use]
    pub fn with_shape(self, shape: BlockShape<'_>) -> BlockShape<'static> {
        use Cow::{Borrowed, Owned};

        match (self.0, shape.0) {
            (Borrowed(a), Borrowed(b)) => {
                let mut vec = Vec::with_capacity(a.len() + b.len());
                vec.copy_from_slice(a);
                vec.copy_from_slice(b);
                BlockShape(Owned(vec))
            }
            (Owned(mut a), Borrowed(b)) | (Borrowed(b), Owned(mut a)) => {
                a.copy_from_slice(b);
                BlockShape(Owned(a))
            }
            (Owned(mut a), Owned(b)) => {
                a.extend(b);
                BlockShape(Owned(a))
            }
        }
    }

    /// Creates an owned [`BlockShape`], cloning data if necessary.
    #[must_use]
    pub fn into_owned(self) -> BlockShape<'static> {
        use Cow::{Borrowed, Owned};

        match self.0 {
            Borrowed(slice) => BlockShape(Owned(slice.to_vec())),
            Owned(vec) => BlockShape(Owned(vec)),
        }
    }
}

impl Default for BlockShape<'_> {
    fn default() -> Self { Self::FULL }
}

impl Add<BlockShape<'_>> for BlockShape<'_> {
    type Output = BlockShape<'static>;

    fn add(self, rhs: BlockShape<'_>) -> Self::Output { self.with_shape(rhs) }
}

// -------------------------------------------------------------------------------------------------

/// A block's axis-aligned bounding box (AABB).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlockAabb {
    /// The minimum corner of the AABB.
    min: DVec3,
    /// The maximum corner of the AABB.
    max: DVec3,
}

impl BlockAabb {
    /// An empty block.
    pub const EMPTY: Self =
        BlockAabb { min: DVec3::new(0.0, 0.0, 0.0), max: DVec3::new(0.0, 0.0, 0.0) };
    /// A full block.
    pub const FULL: Self =
        BlockAabb { min: DVec3::new(0.0, 0.0, 0.0), max: DVec3::new(1.0, 1.0, 1.0) };

    /// Creates a new [`BlockShape`] from the given min and max coordinates.
    #[must_use]
    pub const fn new(min: DVec3, max: DVec3) -> Self {
        if (max.x - min.x) > EPSILON && (max.y - min.y) > EPSILON && (max.z - min.z) > EPSILON {
            BlockAabb { min, max }
        } else {
            BlockAabb::EMPTY
        }
    }

    /// Creates a new [`BlockShape`] from the given set of [`BlockAabb`]s.
    #[inline]
    #[must_use]
    pub const fn new_xyz(
        min_x: f64,
        min_y: f64,
        min_z: f64,
        max_x: f64,
        max_y: f64,
        max_z: f64,
    ) -> Self {
        Self::new(DVec3::new(min_x, min_y, min_z), DVec3::new(max_x, max_y, max_z))
    }

    /// Creates a new [`BlockShape`] from any two corner points.
    #[must_use]
    pub const fn new_from_corners(a: DVec3, b: DVec3) -> Self {
        if (a.x - b.x).abs() > EPSILON && (a.y - b.y).abs() > EPSILON && (a.z - b.z).abs() > EPSILON
        {
            BlockAabb {
                min: DVec3::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z)),
                max: DVec3::new(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z)),
            }
        } else {
            BlockAabb::EMPTY
        }
    }

    /// Returns `true` if the AABB is empty (i.e., has zero or less volume).
    #[inline]
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        (self.max.x - self.min.x) < EPSILON
            || (self.max.y - self.min.y) < EPSILON
            || (self.max.z - self.min.z) < EPSILON
    }
}
