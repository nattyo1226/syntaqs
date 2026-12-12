//! Internal storage construction contracts and allocation checks.

use crate::{ExportError, matrix::metadata::Storage};
use std::alloc::Layout;

#[cfg(feature = "ndarray")]
mod ndarray;
#[cfg(feature = "sprs")]
mod sprs;
pub(crate) mod vec;

type FlatEntry<C> = Result<(usize, C), syntaqs_core::space::DimensionOverflow>;

// Storage adapters share coordinate extraction, metadata and precision handling.
pub(crate) trait VectorStorage<C>: Sized {
    // Check the destination shape before evaluating an expression.
    fn validate_dimension(dimension: usize) -> Result<(), ExportError>;

    fn build(
        dimension: usize,
        entries: impl ExactSizeIterator<Item = FlatEntry<C>>,
    ) -> Result<Self, ExportError>;
}

pub(crate) trait MatrixStorage<C>: Sized {
    const STORAGE: Storage;
    type Builder: MatrixBuilder<C, Output = Self>;
    fn builder(dimension: usize) -> Result<Self::Builder, ExportError>;
}

pub(crate) trait MatrixBuilder<C> {
    type Output;
    fn column(
        &mut self,
        col: usize,
        entries: impl ExactSizeIterator<Item = FlatEntry<C>>,
    ) -> Result<(), ExportError>;
    fn finish(self) -> Result<Self::Output, ExportError>;
}

fn validate_length<T>(length: usize) -> Result<(), ExportError> {
    Layout::array::<T>(length).map_err(|_| ExportError::SizeOverflow)?;
    Ok(())
}

pub(crate) fn reserve<T>(values: &mut Vec<T>, additional: usize) -> Result<(), ExportError> {
    let length = values
        .len()
        .checked_add(additional)
        .ok_or(ExportError::SizeOverflow)?;
    validate_length::<T>(length)?;
    values.try_reserve(additional)?;
    Ok(())
}
