//! Concrete Windows ML classes retain their feature and element kinds.
//! No assumptions about the shape of the data, device or inference output.
use crate::winrt_error::failed;
use creusot_std::prelude::*;
use windows::AI::MachineLearning::{
    ImageFeatureDescriptor, ImageFeatureValue, LearningModelFeatureKind, MapFeatureDescriptor,
    SequenceFeatureDescriptor, TensorBoolean, TensorDouble, TensorFeatureDescriptor, TensorFloat,
    TensorFloat16Bit, TensorInt8Bit, TensorInt16Bit, TensorInt32Bit, TensorInt64Bit, TensorKind,
    TensorString, TensorUInt8Bit, TensorUInt16Bit, TensorUInt32Bit, TensorUInt64Bit,
};
use windows::core::Result as WinResult;

extern_spec! {
    impl TensorBoolean {
        #[ensures(match result { Ok(v) => v == LearningModelFeatureKind::Tensor, Err(e) => failed(e) })]
        fn Kind(&self) -> WinResult<LearningModelFeatureKind>;

        #[ensures(match result { Ok(v) => v == TensorKind::Boolean, Err(e) => failed(e) })]
        fn TensorKind(&self) -> WinResult<TensorKind>;
    }
    impl TensorDouble {
        #[ensures(match result { Ok(v) => v == LearningModelFeatureKind::Tensor, Err(e) => failed(e) })]
        fn Kind(&self) -> WinResult<LearningModelFeatureKind>;

        #[ensures(match result { Ok(v) => v == TensorKind::Double, Err(e) => failed(e) })]
        fn TensorKind(&self) -> WinResult<TensorKind>;
    }
    impl TensorFloat {
        #[ensures(match result { Ok(v) => v == LearningModelFeatureKind::Tensor, Err(e) => failed(e) })]
        fn Kind(&self) -> WinResult<LearningModelFeatureKind>;

        #[ensures(match result { Ok(v) => v == TensorKind::Float, Err(e) => failed(e) })]
        fn TensorKind(&self) -> WinResult<TensorKind>;
    }
    impl TensorFloat16Bit {
        #[ensures(match result { Ok(v) => v == LearningModelFeatureKind::Tensor, Err(e) => failed(e) })]
        fn Kind(&self) -> WinResult<LearningModelFeatureKind>;

        #[ensures(match result { Ok(v) => v == TensorKind::Float16, Err(e) => failed(e) })]
        fn TensorKind(&self) -> WinResult<TensorKind>;
    }
    impl TensorInt16Bit {
        #[ensures(match result { Ok(v) => v == LearningModelFeatureKind::Tensor, Err(e) => failed(e) })]
        fn Kind(&self) -> WinResult<LearningModelFeatureKind>;

        #[ensures(match result { Ok(v) => v == TensorKind::Int16, Err(e) => failed(e) })]
        fn TensorKind(&self) -> WinResult<TensorKind>;
    }
    impl TensorInt32Bit {
        #[ensures(match result { Ok(v) => v == LearningModelFeatureKind::Tensor, Err(e) => failed(e) })]
        fn Kind(&self) -> WinResult<LearningModelFeatureKind>;

        #[ensures(match result { Ok(v) => v == TensorKind::Int32, Err(e) => failed(e) })]
        fn TensorKind(&self) -> WinResult<TensorKind>;
    }
    impl TensorInt64Bit {
        #[ensures(match result { Ok(v) => v == LearningModelFeatureKind::Tensor, Err(e) => failed(e) })]
        fn Kind(&self) -> WinResult<LearningModelFeatureKind>;

        #[ensures(match result { Ok(v) => v == TensorKind::Int64, Err(e) => failed(e) })]
        fn TensorKind(&self) -> WinResult<TensorKind>;
    }
    impl TensorInt8Bit {
        #[ensures(match result { Ok(v) => v == LearningModelFeatureKind::Tensor, Err(e) => failed(e) })]
        fn Kind(&self) -> WinResult<LearningModelFeatureKind>;

        #[ensures(match result { Ok(v) => v == TensorKind::Int8, Err(e) => failed(e) })]
        fn TensorKind(&self) -> WinResult<TensorKind>;
    }
    impl TensorString {
        #[ensures(match result { Ok(v) => v == LearningModelFeatureKind::Tensor, Err(e) => failed(e) })]
        fn Kind(&self) -> WinResult<LearningModelFeatureKind>;

        #[ensures(match result { Ok(v) => v == TensorKind::String, Err(e) => failed(e) })]
        fn TensorKind(&self) -> WinResult<TensorKind>;
    }
    impl TensorUInt16Bit {
        #[ensures(match result { Ok(v) => v == LearningModelFeatureKind::Tensor, Err(e) => failed(e) })]
        fn Kind(&self) -> WinResult<LearningModelFeatureKind>;

        #[ensures(match result { Ok(v) => v == TensorKind::UInt16, Err(e) => failed(e) })]
        fn TensorKind(&self) -> WinResult<TensorKind>;
    }
    impl TensorUInt32Bit {
        #[ensures(match result { Ok(v) => v == LearningModelFeatureKind::Tensor, Err(e) => failed(e) })]
        fn Kind(&self) -> WinResult<LearningModelFeatureKind>;

        #[ensures(match result { Ok(v) => v == TensorKind::UInt32, Err(e) => failed(e) })]
        fn TensorKind(&self) -> WinResult<TensorKind>;
    }
    impl TensorUInt64Bit {
        #[ensures(match result { Ok(v) => v == LearningModelFeatureKind::Tensor, Err(e) => failed(e) })]
        fn Kind(&self) -> WinResult<LearningModelFeatureKind>;

        #[ensures(match result { Ok(v) => v == TensorKind::UInt64, Err(e) => failed(e) })]
        fn TensorKind(&self) -> WinResult<TensorKind>;
    }
    impl TensorUInt8Bit {
        #[ensures(match result { Ok(v) => v == LearningModelFeatureKind::Tensor, Err(e) => failed(e) })]
        fn Kind(&self) -> WinResult<LearningModelFeatureKind>;

        #[ensures(match result { Ok(v) => v == TensorKind::UInt8, Err(e) => failed(e) })]
        fn TensorKind(&self) -> WinResult<TensorKind>;
    }
    impl ImageFeatureDescriptor {
        #[ensures(match result { Ok(v) => v == LearningModelFeatureKind::Image, Err(e) => failed(e) })]
        fn Kind(&self) -> WinResult<LearningModelFeatureKind>;
    }
    impl ImageFeatureValue {
        #[ensures(match result { Ok(v) => v == LearningModelFeatureKind::Image, Err(e) => failed(e) })]
        fn Kind(&self) -> WinResult<LearningModelFeatureKind>;
    }
    impl MapFeatureDescriptor {
        #[ensures(match result { Ok(v) => v == LearningModelFeatureKind::Map, Err(e) => failed(e) })]
        fn Kind(&self) -> WinResult<LearningModelFeatureKind>;
    }
    impl SequenceFeatureDescriptor {
        #[ensures(match result { Ok(v) => v == LearningModelFeatureKind::Sequence, Err(e) => failed(e) })]
        fn Kind(&self) -> WinResult<LearningModelFeatureKind>;
    }
    impl TensorFeatureDescriptor {
        #[ensures(match result { Ok(v) => v == LearningModelFeatureKind::Tensor, Err(e) => failed(e) })]
        fn Kind(&self) -> WinResult<LearningModelFeatureKind>;
    }
}
