use std::io::{self, Cursor};

use deserx::ser::{SerXml, SerializeStart, XmlSerializer};
use quick_xml::events::{BytesEnd, BytesStart, BytesText, Event};

pub fn to_string<T>(t: &T) -> Result<String, quick_xml::Error>
where
    T: SerXml,
{
    let raw = Cursor::new(Vec::new());
    let mut serializer = QuickXmlSerializer::from_writer(raw);
    t.serialize(&mut serializer)?;
    Ok(String::from_utf8(serializer.into_inner().into_inner()).unwrap())
}

struct QuickXmlSerializer<W> {
    writer: quick_xml::Writer<W>,
}

impl<W> QuickXmlSerializer<W> {
    pub fn into_inner(self) -> W {
        self.writer.into_inner()
    }
}

impl<W> QuickXmlSerializer<W> {
    pub fn from_writer(writer: W) -> Self {
        Self {
            writer: quick_xml::Writer::new(writer),
        }
    }
}

impl<'a, W> XmlSerializer for &'a mut QuickXmlSerializer<W>
where
    W: io::Write,
{
    type Ok = ();
    type Error = quick_xml::Error;

    type SerializeStart = EventSerializer<'a, W>;

    fn serialize_start(self, name: &'static str) -> Result<Self::SerializeStart, Self::Error> {
        Ok(EventSerializer::new(self, name))
    }
    fn serialize_text(self, text: &str) -> Result<(), Self::Error> {
        self.writer.write_event(Event::Text(BytesText::new(text)))?;
        Ok(())
    }
    fn serialize_end(self, name: &str) -> Result<Self::Ok, Self::Error> {
        todo!()
    }
}

pub struct EventSerializer<'a, W> {
    ser: &'a mut QuickXmlSerializer<W>,
    start: BytesStart<'a>,
    // end: BytesEnd<'a>,
}

impl<'a, W> EventSerializer<'a, W> {
    fn new(ser: &'a mut QuickXmlSerializer<W>, name: &'a str) -> Self {
        let start = BytesStart::new(name);
        Self { ser, start }
    }
}

impl<'a, W> SerializeStart for EventSerializer<'a, W>
where
    W: io::Write,
{
    type Ok = ();
    type Error = quick_xml::Error;

    fn finish_start(&mut self) -> Result<(), Self::Error> {
        self.ser
            .writer
            .write_event(Event::Start(self.start.clone()))?;
        Ok(())
    }

    fn serialize_elem<T>(
        &mut self,
        value: &T,
        name: Option<&'static str>,
    ) -> Result<(), Self::Error>
    where
        T: SerXml,
    {
        value.serialize_as_elem(&mut *self.ser, name)?;
        Ok(())
    }

    fn serialize_text(&mut self, text: &str) -> Result<(), Self::Error> {
        self.ser
            .writer
            .write_event(Event::Text(BytesText::new(text)))?;
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        let EventSerializer { ser, start } = self;
        ser.writer.write_event(Event::End(start.to_end()))?;
        Ok(())
    }
}
