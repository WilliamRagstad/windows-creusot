// Metadata only. Models and image pixels stay in memory. Load no weights,
// run no inference, and request no hardware-specific execution provider.
use windows::{
    AI::MachineLearning::*,
    Graphics::Imaging::BitmapPixelFormat,
    Media::VideoFrame,
    Storage::Streams::{DataWriter, InMemoryRandomAccessStream, RandomAccessStreamReference},
};

fn model(bytes: &[u8]) -> Result<LearningModel> {
    let stream = InMemoryRandomAccessStream::new()?;
    let writer = DataWriter::new()?;
    writer.WriteBytes(bytes)?;
    let written = stream.WriteAsync(&writer.DetachBuffer()?)?.join()?;
    assert_eq!(written as usize, bytes.len());
    stream.Seek(0)?;
    let reference = RandomAccessStreamReference::CreateFromStream(&stream)?;
    LearningModel::LoadFromStream(&reference)
}

fn image() -> Result<ImageFeatureValue> {
    let frame = VideoFrame::Create(BitmapPixelFormat::Bgra8, 2, 2)?;
    ImageFeatureValue::CreateFromVideoFrame(&frame)
}

fn image_descriptor() -> Result<ImageFeatureDescriptor> {
    model(FRAMES)?.InputFeatures()?.GetAt(0)?.cast()
}

fn tensor_descriptor() -> Result<TensorFeatureDescriptor> {
    model(ROWS)?.InputFeatures()?.GetAt(0)?.cast()
}

fn sequence_descriptor() -> Result<SequenceFeatureDescriptor> {
    model(ROWS)?.OutputFeatures()?.GetAt(0)?.cast()
}

fn map_descriptor() -> Result<MapFeatureDescriptor> {
    sequence_descriptor()?.ElementDescriptor()?.cast()
}

// Only setup may be unavailable on a given Windows image. Once an object
// exists, all requested getters must succeed and pass the compiled clauses.
fn unavailable(label: &str, error: &Error) {
    let hr = error.code().0;
    assert!(hr < 0, "WinML setup returned an invalid error: {error:?}");
    println!(
        "UNAVAILABLE\t{label}\tWinML fixture HRESULT 0x{:08X}",
        hr as u32
    );
}
