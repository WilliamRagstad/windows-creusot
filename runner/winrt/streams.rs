// Repeat the same trace through the runtime class and its actual COM interface.
// Join every operation before detaching, closing or reusing its backing store.
use windows::{
    Foundation::{
        DateTime, IClosable, IMemoryBuffer, IMemoryBufferReference, MemoryBuffer, TimeSpan,
        TypedEventHandler,
    },
    Storage::Streams::{
        ByteOrder, DataReader, IBuffer, IDataReader, IDataWriter, IInputStream, IOutputStream,
        IRandomAccessStream, IRandomAccessStreamReference, InputStreamOptions, RandomAccessStream,
        UnicodeEncoding,
    },
    core::IInspectable,
};

fn buffer_from(bytes: &[u8]) -> Result<IBuffer> {
    let writer = DataWriter::new()?;
    writer.WriteBytes(bytes)?;
    writer.DetachBuffer()
}

fn bytes_in(buffer: &IBuffer) -> Result<Vec<u8>> {
    let mut bytes = vec![0; buffer.Length()? as usize];
    DataReader::FromBuffer(buffer)?
        .ReadBytes(&mut bytes)
        .expect("reading buffer.Length() bytes");
    Ok(bytes)
}

fn memory_scenarios() -> Result<()> {
    let buffer = buffer_from(&[1, 2, 3, 4])?;
    assert!(call!(IBuffer::Capacity(&buffer))? >= 4);
    assert_eq!(call!(IBuffer::Length(&buffer))?, 4);
    call!(IBuffer::SetLength(&buffer, 3))?;
    assert_eq!(bytes_in(&buffer)?, [1, 2, 3]);
    let memory = call!(Buffer::CreateMemoryBufferOverIBuffer(&buffer))?;
    let reference = call!(MemoryBuffer::CreateReference(&memory))?;
    assert!(call!(IMemoryBufferReference::Capacity(&reference))? >= 3);
    let callback = TypedEventHandler::<IMemoryBufferReference, IInspectable>::new(|_, _| Ok(()));
    let cookie = call!(IMemoryBufferReference::Closed(&reference, &callback))?;
    call!(IMemoryBufferReference::RemoveClosed(&reference, cookie))?;
    let copy = call!(Buffer::CreateCopyFromMemoryBuffer(&memory))?;
    call!(IMemoryBufferReference::Close(&reference))?;
    call!(MemoryBuffer::Close(&memory))?;
    // Memory buffers expose capacity. Explicitly publish the copied
    // three-byte payload as the readable prefix of the resulting IBuffer.
    eprintln!(
        "Memory copy length {} capacity {}",
        copy.Length()?,
        copy.Capacity()?
    );
    assert!(copy.Capacity()? >= 3);
    call!(Buffer::SetLength(&copy, 3))?;
    let reader = call!(DataReader::FromBuffer(&copy))?;
    let mut prefix = [0; 3];
    call!(DataReader::ReadBytes(&reader, &mut prefix))?;
    assert_eq!(prefix, [1, 2, 3]);
    let independent: IMemoryBuffer = call!(MemoryBuffer::Create(13))?.cast()?;
    let reference = call!(IMemoryBuffer::CreateReference(&independent))?;
    assert_eq!(reference.Capacity()?, 13);
    let closer: IClosable = reference.cast()?;
    call!(IClosable::Close(&closer))?;
    call!(IMemoryBuffer::Close(&independent))?;
    Ok(())
}

macro_rules! transfer {
    ($w:ident, $r:ident) => {{
        for order in [ByteOrder::LittleEndian, ByteOrder::BigEndian] {
            let frame = InMemoryRandomAccessStream::new()?;
            let output = frame.GetOutputStreamAt(0)?;
            let writer: $w = call!(DataWriter::CreateDataWriter(&output))?.cast()?;
            let id = GUID::from_u128(0x00112233_4455_6677_8899_aabbccddeeff);
            let epoch = DateTime {
                universal_time: 116444736000000000,
            };
            let span = TimeSpan { duration: -517 };
            let text = HSTRING::from("aÅ🦀");
            let raw = buffer_from(&[1, 2, 3])?;
            call!($w::SetByteOrder(&writer, order))?;
            assert_eq!(call!($w::ByteOrder(&writer))?, order);
            call!($w::SetUnicodeEncoding(&writer, UnicodeEncoding::Utf8))?;
            assert_eq!(call!($w::UnicodeEncoding(&writer))?, UnicodeEncoding::Utf8);
            call!($w::WriteUInt16(&writer, 0x1234))?;
            call!($w::WriteByte(&writer, 255))?;
            call!($w::WriteBytes(&writer, &[0, 7]))?;
            call!($w::WriteBoolean(&writer, true))?;
            call!($w::WriteInt16(&writer, i16::MIN))?;
            call!($w::WriteInt32(&writer, -1))?;
            call!($w::WriteInt64(&writer, i64::MAX))?;
            call!($w::WriteUInt32(&writer, u32::MAX))?;
            call!($w::WriteUInt64(&writer, 1 << 60))?;
            call!($w::WriteSingle(&writer, -3.25))?;
            call!($w::WriteDouble(&writer, 1.125))?;
            call!($w::WriteGuid(&writer, id))?;
            call!($w::WriteDateTime(&writer, epoch))?;
            call!($w::WriteTimeSpan(&writer, span))?;
            call!($w::WriteBuffer(&writer, &raw))?;
            call!($w::WriteBufferRange(&writer, &raw, 1, 2))?;
            let units = call!($w::MeasureString(&writer, &text))?;
            assert_eq!(units, 7);
            assert_eq!(call!($w::WriteString(&writer, &text))?, units);
            let size = call!($w::UnstoredBufferLength(&writer))?;
            assert_eq!(call!($w::StoreAsync(&writer))?.join()?, size);
            assert!(call!($w::FlushAsync(&writer))?.join()?);
            assert_eq!(call!($w::UnstoredBufferLength(&writer))?, 0);
            let _output = call!($w::DetachStream(&writer))?;
            assert_eq!(frame.Size()?, size as u64);

            // An independent read checks actual byte order, rather than only
            // exercising the mutually inverse writer and reader.
            let prefix = frame
                .GetInputStreamAt(0)?
                .ReadAsync(&Buffer::Create(2)?, 2, InputStreamOptions::None)?
                .join()?;
            let expected = if order == ByteOrder::LittleEndian {
                [0x34, 0x12]
            } else {
                [0x12, 0x34]
            };
            assert_eq!(bytes_in(&prefix)?, expected);

            let input = frame.GetInputStreamAt(0)?;
            let reader: $r = call!(DataReader::CreateDataReader(&input))?.cast()?;
            call!($r::SetByteOrder(&reader, order))?;
            assert_eq!(call!($r::ByteOrder(&reader))?, order);
            call!($r::SetUnicodeEncoding(&reader, UnicodeEncoding::Utf8))?;
            assert_eq!(call!($r::UnicodeEncoding(&reader))?, UnicodeEncoding::Utf8);
            call!($r::SetInputStreamOptions(&reader, InputStreamOptions::None))?;
            assert_eq!(
                call!($r::InputStreamOptions(&reader))?,
                InputStreamOptions::None
            );
            assert_eq!(call!($r::LoadAsync(&reader, size))?.join()?, size);
            assert_eq!(call!($r::UnconsumedBufferLength(&reader))?, size);
            assert_eq!(call!($r::ReadUInt16(&reader))?, 0x1234);
            assert_eq!(call!($r::ReadByte(&reader))?, 255);
            let mut pair = [0; 2];
            call!($r::ReadBytes(&reader, &mut pair))?;
            assert_eq!(pair, [0, 7]);
            assert!(call!($r::ReadBoolean(&reader))?);
            assert_eq!(call!($r::ReadInt16(&reader))?, i16::MIN);
            assert_eq!(call!($r::ReadInt32(&reader))?, -1);
            assert_eq!(call!($r::ReadInt64(&reader))?, i64::MAX);
            assert_eq!(call!($r::ReadUInt32(&reader))?, u32::MAX);
            assert_eq!(call!($r::ReadUInt64(&reader))?, 1 << 60);
            assert_eq!(call!($r::ReadSingle(&reader))?, -3.25);
            assert_eq!(call!($r::ReadDouble(&reader))?, 1.125);
            assert_eq!(call!($r::ReadGuid(&reader))?, id);
            assert_eq!(call!($r::ReadDateTime(&reader))?, epoch);
            assert_eq!(call!($r::ReadTimeSpan(&reader))?, span);
            let slice = call!($r::ReadBuffer(&reader, 5))?;
            assert_eq!(bytes_in(&slice)?, [1, 2, 3, 2, 3]);
            assert_eq!(call!($r::ReadString(&reader, units))?, text);
            assert_eq!(call!($r::UnconsumedBufferLength(&reader))?, 0);
            assert!(call!($r::ReadByte(&reader)).is_err());
            let _input = call!($r::DetachStream(&reader))?;

            let standalone = call!(DataWriter::new())?;
            let w: $w = standalone.cast()?;
            w.WriteBytes(&[45, 99])?;
            let saved = call!($w::DetachBuffer(&w))?;
            call!(DataWriter::Close(&standalone))?;
            let standalone = call!(DataReader::FromBuffer(&saved))?;
            let r: $r = standalone.cast()?;
            let restored = call!($r::DetachBuffer(&r))?;
            call!(DataReader::Close(&standalone))?;
            assert_eq!(bytes_in(&restored)?, [45, 99]);
        }
    }};
}

macro_rules! positions {
    ($s:ident) => {{
        let stream: $s = call!(InMemoryRandomAccessStream::new())?.cast()?;
        assert!(call!($s::CanRead(&stream))?);
        assert!(call!($s::CanWrite(&stream))?);
        let sample = buffer_from(&[19, 20, 21, 22])?;
        assert_eq!(call!($s::WriteAsync(&stream, &sample))?.join()?, 4);
        assert!(call!($s::FlushAsync(&stream))?.join()?);
        assert_eq!(call!($s::Size(&stream))?, 4);
        assert_eq!(call!($s::Position(&stream))?, 4);
        call!($s::Seek(&stream, 1))?;
        let read = call!($s::ReadAsync(
            &stream,
            &Buffer::Create(3)?,
            3,
            InputStreamOptions::None
        ))?
        .join()?;
        assert_eq!(bytes_in(&read)?, [20, 21, 22]);
        let cloned = call!($s::CloneStream(&stream))?;
        cloned.Seek(2)?;
        assert_eq!(call!($s::Position(&stream))?, 4);
        assert_eq!(cloned.Position()?, 2);
        let output = call!($s::GetOutputStreamAt(&stream, 0))?;
        assert_eq!(
            call!(IOutputStream::WriteAsync(&output, &sample))?.join()?,
            4
        );
        assert!(call!(IOutputStream::FlushAsync(&output))?.join()?);
        call!(IOutputStream::Close(&output))?;
        let input = call!($s::GetInputStreamAt(&stream, 2))?;
        let read = call!(IInputStream::ReadAsync(
            &input,
            &Buffer::Create(2)?,
            2,
            InputStreamOptions::None
        ))?
        .join()?;
        assert_eq!(bytes_in(&read)?, [21, 22]);
        call!(IInputStream::Close(&input))?;
        call!($s::Seek(&stream, 0))?;
        call!($s::SetSize(&stream, 3))?;
        assert_eq!(call!($s::Size(&stream))?, 3);
        call!($s::Close(&stream))?;
    }};
}

fn transfer_scenarios() -> Result<()> {
    transfer!(DataWriter, DataReader);
    transfer!(IDataWriter, IDataReader);
    Ok(())
}

fn position_scenarios() -> Result<()> {
    positions!(InMemoryRandomAccessStream);
    positions!(IRandomAccessStream);
    Ok(())
}

fn stream_scenarios() -> Result<()> {
    let stream = InMemoryRandomAccessStream::new()?;
    let sample = buffer_from(&[42, 43, 44])?;
    assert_eq!(stream.WriteAsync(&sample)?.join()?, 3);
    stream.Seek(0)?;
    let reference = call!(RandomAccessStreamReference::CreateFromStream(&stream))?;
    assert_eq!(
        call!(RandomAccessStreamReference::OpenReadAsync(&reference))?
            .join()?
            .Size()?,
        3
    );
    let iface: IRandomAccessStreamReference = reference.cast()?;
    assert_eq!(
        call!(IRandomAccessStreamReference::OpenReadAsync(&iface))?
            .join()?
            .Size()?,
        3
    );

    let sink = InMemoryRandomAccessStream::new()?;
    let input = stream.GetInputStreamAt(0)?;
    let output = sink.GetOutputStreamAt(0)?;
    assert_eq!(
        call!(RandomAccessStream::CopySizeAsync(&input, &output, 2))?.join()?,
        2
    );
    assert_eq!(
        call!(RandomAccessStream::CopyAsync(&input, &output))?.join()?,
        1
    );
    let input = stream.GetInputStreamAt(0)?;
    let output = sink.GetOutputStreamAt(3)?;
    assert_eq!(
        call!(RandomAccessStream::CopyAndCloseAsync(&input, &output))?.join()?,
        3
    );
    assert_eq!(sink.Size()?, 6);
    Ok(())
}
