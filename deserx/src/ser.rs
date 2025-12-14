mod impls;

pub trait SerXml: Sized {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: XmlSerializer;
    fn serialize_as_elem<S>(
        &self,
        serializer: S,
        name: Option<&'static str>,
    ) -> Result<S::Ok, S::Error>
    where
        S: XmlSerializer;
}

pub trait XmlSerializer {
    type Ok;
    type Error;

    type SerializeStart: SerializeStart<Ok = Self::Ok, Error = Self::Error>;

    fn serialize_start(self, name: &'static str) -> Result<Self::SerializeStart, Self::Error>;
    fn serialize_text(self, text: &str) -> Result<(), Self::Error>;
    fn serialize_end(self, name: &str) -> Result<Self::Ok, Self::Error>;
}

pub trait SerializeStart: Sized {
    type Ok;
    type Error;

    fn finish_start(&mut self) -> Result<(), Self::Error>;

    fn serialize_elem<T>(
        &mut self,
        value: &T,
        name: Option<&'static str>,
    ) -> Result<(), Self::Error>
    where
        T: SerXml;
    fn serialize_text(&mut self, text: &str) -> Result<(), Self::Error>;
    fn end(self) -> Result<Self::Ok, Self::Error>;
}
