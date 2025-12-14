use deserx::ser::{SerXml, SerializeStart};

struct Common {
    name: String,
}

impl SerXml for Common {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: deserx::ser::XmlSerializer,
    {
        let mut common = serializer.serialize_start("Common")?;
        common.finish_start()?;
        common.serialize_elem(&self.name, Some("name"))?;
        common.end()
    }
    fn serialize_as_elem<S>(
        &self,
        serializer: S,
        name: Option<&'static str>,
    ) -> Result<S::Ok, S::Error>
    where
        S: deserx::ser::XmlSerializer,
    {
        let mut common = serializer.serialize_start(name.unwrap_or("Common"))?;
        common.finish_start()?;
        common.serialize_elem(&self.name, Some("name"))?;
        common.end()
    }
}

#[test]
fn serialize_common() {
    let data = Common {
        name: "child content".to_string(),
    };

    let actual = deserx_quick_xml::to_string(&data).unwrap();

    assert_eq!(
        actual,
        "<Common>\
            <name>child content</name>\
        </Common>"
    );
}
