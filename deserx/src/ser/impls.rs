use crate::ser::{SerXml, SerializeStart};

impl SerXml for String {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: super::XmlSerializer,
    {
        todo!()
    }
    fn serialize_as_elem<S>(
        &self,
        serializer: S,
        name: Option<&'static str>,
    ) -> Result<S::Ok, S::Error>
    where
        S: super::XmlSerializer,
    {
        let mut elem = serializer.serialize_start(name.unwrap())?;
        elem.finish_start()?;
        elem.serialize_text(&self)?;
        elem.end()
    }
}
