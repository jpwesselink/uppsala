//! A simpleContent restriction with an inline `<simpleType>` (XSD 1.0
//! Structures §3.4.2, complex type with simple content, clause 2 of the
//! {content type} mapping): when the base is a complex type whose content is
//! mixed and emptiable, the value type is that `<simpleType>`, further
//! restricted by the facets next to it. An xsi:type naming such a type must
//! still derive from the declared type (§3.4.6, Type Derivation OK
//! (Complex)).
//!
//! The particleless complexContent and anonymous list item type tests cover
//! constructs that already worked; they are kept as regression tests.

mod common;
use common::parse;

fn errors(xsd: &str, xml: &str) -> Vec<String> {
    let schema = parse(xsd).expect("schema parses");
    let validator = uppsala::XsdValidator::from_schema(&schema).expect("schema loads");
    let doc = parse(xml).expect("instance parses");
    validator
        .validate(&doc)
        .iter()
        .map(|e| e.to_string())
        .collect()
}

fn assert_valid(xsd: &str, xml: &str) {
    let errs = errors(xsd, xml);
    assert!(errs.is_empty(), "{xml}: expected valid, got {errs:?}");
}

fn assert_invalid(xsd: &str, xml: &str) {
    let errs = errors(xsd, xml);
    assert!(!errs.is_empty(), "{xml}: expected invalid, got no errors");
}

// ─── complexContent extension / restriction without particles ──────────

const EMPTY_BASE_EXTENSION: &str = r#"<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"
    xmlns:t="urn:t" targetNamespace="urn:t" elementFormDefault="qualified">
  <xs:complexType name="Base" abstract="true"/>
  <xs:complexType name="Derived">
    <xs:complexContent>
      <xs:extension base="t:Base">
        <xs:attribute name="a" type="xs:positiveInteger"/>
      </xs:extension>
    </xs:complexContent>
  </xs:complexType>
  <xs:element name="Root" type="t:Derived"/>
</xs:schema>"#;

#[test]
fn particleless_extension_of_empty_base_is_empty() {
    assert_valid(EMPTY_BASE_EXTENSION, r#"<Root xmlns="urn:t" a="3"/>"#);
    assert_invalid(EMPTY_BASE_EXTENSION, r#"<Root xmlns="urn:t" a="0"/>"#);
    assert_invalid(EMPTY_BASE_EXTENSION, r#"<Root xmlns="urn:t"><X/></Root>"#);
    assert_invalid(EMPTY_BASE_EXTENSION, r#"<Root xmlns="urn:t">text</Root>"#);
}

/// The base reached through an xsi:type, as a Lanczos algorithm is.
#[test]
fn particleless_extension_through_xsi_type() {
    let xsd = r#"<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"
    xmlns:t="urn:t" targetNamespace="urn:t" elementFormDefault="qualified">
  <xs:complexType name="Base" abstract="true"/>
  <xs:complexType name="Derived">
    <xs:complexContent>
      <xs:extension base="t:Base">
        <xs:attribute name="a" type="xs:positiveInteger"/>
      </xs:extension>
    </xs:complexContent>
  </xs:complexType>
  <xs:element name="Root" type="t:Base"/>
</xs:schema>"#;
    let ok = r#"<Root xmlns="urn:t" xmlns:t="urn:t" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
        xsi:type="t:Derived" a="2"/>"#;
    assert_valid(xsd, ok);
    let child = r#"<Root xmlns="urn:t" xmlns:t="urn:t" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
        xsi:type="t:Derived"><Anything/></Root>"#;
    assert_invalid(xsd, child);
}

const SEQUENCE_BASE: &str = r#"<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"
    xmlns:t="urn:t" targetNamespace="urn:t" elementFormDefault="qualified">
  <xs:complexType name="Base">
    <xs:sequence>
      <xs:element name="A" type="xs:int"/>
    </xs:sequence>
  </xs:complexType>
  <xs:complexType name="Ext">
    <xs:complexContent>
      <xs:extension base="t:Base">
        <xs:attribute name="a" type="xs:int"/>
      </xs:extension>
    </xs:complexContent>
  </xs:complexType>
  <xs:element name="Root" type="t:Ext"/>
</xs:schema>"#;

#[test]
fn particleless_extension_keeps_base_sequence() {
    assert_valid(
        SEQUENCE_BASE,
        r#"<Root xmlns="urn:t" a="1"><A>5</A></Root>"#,
    );
    assert_invalid(SEQUENCE_BASE, r#"<Root xmlns="urn:t"/>"#);
    assert_invalid(SEQUENCE_BASE, r#"<Root xmlns="urn:t"><A>x</A></Root>"#);
    assert_invalid(SEQUENCE_BASE, r#"<Root xmlns="urn:t"><A>5</A><B/></Root>"#);
}

#[test]
fn particleless_extension_keeps_base_choice() {
    let xsd = r#"<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"
    xmlns:t="urn:t" targetNamespace="urn:t" elementFormDefault="qualified">
  <xs:complexType name="Base">
    <xs:choice>
      <xs:element name="A" type="xs:int"/>
      <xs:element name="B" type="xs:int"/>
    </xs:choice>
  </xs:complexType>
  <xs:complexType name="Ext">
    <xs:complexContent>
      <xs:extension base="t:Base">
        <xs:attribute name="a" type="xs:int"/>
      </xs:extension>
    </xs:complexContent>
  </xs:complexType>
  <xs:element name="Root" type="t:Ext"/>
</xs:schema>"#;
    assert_valid(xsd, r#"<Root xmlns="urn:t"><B>1</B></Root>"#);
    assert_invalid(xsd, r#"<Root xmlns="urn:t"><C/></Root>"#);
    assert_invalid(xsd, r#"<Root xmlns="urn:t"><A>1</A><B>1</B></Root>"#);
}

#[test]
fn particleless_restriction_is_empty() {
    let xsd = r#"<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"
    xmlns:t="urn:t" targetNamespace="urn:t" elementFormDefault="qualified">
  <xs:complexType name="Base">
    <xs:sequence>
      <xs:element name="A" type="xs:int" minOccurs="0"/>
    </xs:sequence>
    <xs:attribute name="a" type="xs:int"/>
  </xs:complexType>
  <xs:complexType name="Rst">
    <xs:complexContent>
      <xs:restriction base="t:Base">
        <xs:attribute name="a" type="xs:int"/>
      </xs:restriction>
    </xs:complexContent>
  </xs:complexType>
  <xs:element name="Root" type="t:Rst"/>
</xs:schema>"#;
    assert_valid(xsd, r#"<Root xmlns="urn:t" a="1"/>"#);
    assert_invalid(xsd, r#"<Root xmlns="urn:t"><A>1</A></Root>"#);
}

/// An extension of xs:anyType without particles keeps anyType's content.
#[test]
fn particleless_extension_of_any_type_allows_anything() {
    let xsd = r#"<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"
    xmlns:t="urn:t" targetNamespace="urn:t" elementFormDefault="qualified">
  <xs:complexType name="Open">
    <xs:complexContent>
      <xs:extension base="xs:anyType"/>
    </xs:complexContent>
  </xs:complexType>
  <xs:element name="Root" type="t:Open"/>
</xs:schema>"#;
    assert_valid(xsd, r#"<Root xmlns="urn:t">text<X><Y/></X></Root>"#);
}

// ─── simpleContent restriction of a complex type ─────────────────────────

/// An abstract base extending xs:anyType (mixed, emptiable), restricted to
/// a list type by simpleContent, the base of an element that names the
/// concrete type with xsi:type.
const SIMPLE_CONTENT_RESTRICTION: &str = r#"<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"
    xmlns:t="urn:t" targetNamespace="urn:t" elementFormDefault="qualified">
  <xs:complexType name="ColorType" abstract="true">
    <xs:complexContent>
      <xs:extension base="xs:anyType"/>
    </xs:complexContent>
  </xs:complexType>
  <xs:simpleType name="Byte3">
    <xs:restriction>
      <xs:simpleType>
        <xs:list itemType="xs:unsignedByte"/>
      </xs:simpleType>
      <xs:length value="3"/>
    </xs:restriction>
  </xs:simpleType>
  <xs:complexType name="RGB8">
    <xs:simpleContent>
      <xs:restriction base="t:ColorType">
        <xs:simpleType>
          <xs:restriction base="t:Byte3"/>
        </xs:simpleType>
      </xs:restriction>
    </xs:simpleContent>
  </xs:complexType>
  <xs:complexType name="Code">
    <xs:simpleContent>
      <xs:restriction base="t:ColorType">
        <xs:simpleType>
          <xs:restriction base="xs:token">
            <xs:enumeration value="red"/>
            <xs:enumeration value="green"/>
          </xs:restriction>
        </xs:simpleType>
        <xs:attribute name="note" type="xs:string"/>
      </xs:restriction>
    </xs:simpleContent>
  </xs:complexType>
  <xs:complexType name="Unrelated">
    <xs:simpleContent>
      <xs:extension base="xs:string"/>
    </xs:simpleContent>
  </xs:complexType>
  <xs:element name="Fill" type="t:ColorType"/>
  <xs:element name="Direct" type="t:RGB8"/>
</xs:schema>"#;

fn fill(xsi_type: &str, value: &str) -> String {
    format!(
        r#"<Fill xmlns="urn:t" xmlns:t="urn:t" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:type="{xsi_type}">{value}</Fill>"#
    )
}

#[test]
fn simple_content_restriction_checks_the_value() {
    let xsd = SIMPLE_CONTENT_RESTRICTION;
    assert_valid(xsd, &fill("t:RGB8", "0 128 255"));
    assert_invalid(xsd, &fill("t:RGB8", "0 128 256"));
    assert_invalid(xsd, &fill("t:RGB8", "0 128"));
    assert_invalid(xsd, &fill("t:RGB8", "a b c"));
    assert_invalid(xsd, &fill("t:RGB8", "<X/>"));
    assert_valid(xsd, r#"<Direct xmlns="urn:t">1 2 3</Direct>"#);
    assert_invalid(xsd, r#"<Direct xmlns="urn:t">1 2 300</Direct>"#);
}

#[test]
fn simple_content_restriction_with_facets_and_attributes() {
    let xsd = SIMPLE_CONTENT_RESTRICTION;
    assert_valid(xsd, &fill("t:Code", "red"));
    assert_invalid(xsd, &fill("t:Code", "blue"));
    let with_note = r#"<Fill xmlns="urn:t" xmlns:t="urn:t" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
        xsi:type="t:Code" note="n">green</Fill>"#;
    assert_valid(xsd, with_note);
    let other_attr = r#"<Fill xmlns="urn:t" xmlns:t="urn:t" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
        xsi:type="t:Code" other="n">green</Fill>"#;
    assert_invalid(xsd, other_attr);
}

#[test]
fn xsi_type_not_derived_from_the_declared_type_is_rejected() {
    let xsd = SIMPLE_CONTENT_RESTRICTION;
    let errs = errors(xsd, &fill("t:Unrelated", "1 2 3"));
    assert!(
        errs.iter().any(|e| e.contains("not derived")),
        "expected a derivation error, got {errs:?}"
    );
    // A type derived from it is accepted.
    assert_valid(xsd, &fill("t:RGB8", "1 2 3"));
}

/// xs:anyType is mixed and emptiable, so it can be restricted the same way.
#[test]
fn simple_content_restriction_of_any_type() {
    let xsd = r#"<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"
    xmlns:t="urn:t" targetNamespace="urn:t" elementFormDefault="qualified">
  <xs:complexType name="Small">
    <xs:simpleContent>
      <xs:restriction base="xs:anyType">
        <xs:simpleType>
          <xs:restriction base="xs:int"/>
        </xs:simpleType>
        <xs:maxInclusive value="5"/>
      </xs:restriction>
    </xs:simpleContent>
  </xs:complexType>
  <xs:element name="R" type="t:Small"/>
</xs:schema>"#;
    assert_valid(xsd, r#"<R xmlns="urn:t">5</R>"#);
    assert_invalid(xsd, r#"<R xmlns="urn:t">6</R>"#);
    assert_invalid(xsd, r#"<R xmlns="urn:t">x</R>"#);
    assert_invalid(xsd, r#"<R xmlns="urn:t"><A/></R>"#);
}

fn load_error(body: &str) -> String {
    let xsd = format!(
        r#"<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"
    xmlns:t="urn:t" targetNamespace="urn:t">{body}</xs:schema>"#
    );
    let schema = parse(&xsd).expect("schema parses");
    match uppsala::XsdValidator::from_schema(&schema) {
        Ok(_) => panic!("expected a schema error for {body}"),
        Err(e) => e.to_string(),
    }
}

const INLINE_INT_RESTRICTION: &str = r#"<xs:complexType name="X">
    <xs:simpleContent>
      <xs:restriction base="t:B">
        <xs:simpleType><xs:restriction base="xs:int"/></xs:simpleType>
      </xs:restriction>
    </xs:simpleContent>
  </xs:complexType>"#;

/// src-ct 2: the base must be mixed with an emptiable particle.
#[test]
fn simple_content_restriction_needs_a_mixed_emptiable_base() {
    let not_mixed = r#"<xs:complexType name="B">
    <xs:sequence minOccurs="0"><xs:element name="a"/></xs:sequence>
  </xs:complexType>"#;
    let not_emptiable = r#"<xs:complexType name="B" mixed="true">
    <xs:sequence><xs:element name="a"/></xs:sequence>
  </xs:complexType>"#;
    for base in [not_mixed, not_emptiable] {
        let err = load_error(&format!("{base}{INLINE_INT_RESTRICTION}"));
        assert!(err.contains("mixed, emptiable base"), "{err}");
    }
    let err = load_error(
        r#"<xs:complexType name="X">
    <xs:simpleContent>
      <xs:restriction base="xs:string">
        <xs:simpleType><xs:restriction base="xs:int"/></xs:simpleType>
      </xs:restriction>
    </xs:simpleContent>
  </xs:complexType>"#,
    );
    assert!(err.contains("complex base"), "{err}");
}

/// The facets next to the <simpleType> restrict it, so they cannot widen it.
#[test]
fn simple_content_restriction_facets_restrict_the_inline_type() {
    let err = load_error(
        r#"<xs:complexType name="X">
    <xs:simpleContent>
      <xs:restriction base="xs:anyType">
        <xs:simpleType>
          <xs:restriction base="xs:string"><xs:maxLength value="3"/></xs:restriction>
        </xs:simpleType>
        <xs:maxLength value="10"/>
      </xs:restriction>
    </xs:simpleContent>
  </xs:complexType>"#,
    );
    assert!(err.contains("maxLength"), "{err}");
}

/// Not supported yet: the inline type would have to be checked against the
/// base's value type (§3.4.6, Type Derivation OK (Simple)).
#[test]
fn inline_type_restricting_a_simple_content_base_is_rejected() {
    let base = r#"<xs:complexType name="B">
    <xs:simpleContent><xs:extension base="xs:int"/></xs:simpleContent>
  </xs:complexType>"#;
    let err = load_error(&format!("{base}{INLINE_INT_RESTRICTION}"));
    assert!(err.contains("unsupported"), "{err}");
}

// ─── list with an anonymous item type ────────────────────────────────────

const ANONYMOUS_ITEM_LIST: &str = r#"<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"
    xmlns:t="urn:t" targetNamespace="urn:t" elementFormDefault="qualified">
  <xs:simpleType name="Triplet">
    <xs:restriction>
      <xs:simpleType>
        <xs:list>
          <xs:simpleType>
            <xs:restriction base="xs:integer">
              <xs:minInclusive value="0"/>
              <xs:maxInclusive value="1023"/>
            </xs:restriction>
          </xs:simpleType>
        </xs:list>
      </xs:simpleType>
      <xs:length value="3"/>
    </xs:restriction>
  </xs:simpleType>
  <xs:simpleType name="Codes">
    <xs:list>
      <xs:simpleType>
        <xs:restriction base="xs:token">
          <xs:enumeration value="a"/>
          <xs:enumeration value="b"/>
        </xs:restriction>
      </xs:simpleType>
    </xs:list>
  </xs:simpleType>
  <xs:element name="T" type="t:Triplet"/>
  <xs:element name="C" type="t:Codes"/>
  <xs:element name="E">
    <xs:complexType>
      <xs:attribute name="v" type="t:Triplet"/>
      <xs:attribute name="w">
        <xs:simpleType>
          <xs:list>
            <xs:simpleType>
              <xs:restriction base="xs:int">
                <xs:maxExclusive value="10"/>
              </xs:restriction>
            </xs:simpleType>
          </xs:list>
        </xs:simpleType>
      </xs:attribute>
    </xs:complexType>
  </xs:element>
</xs:schema>"#;

#[test]
fn anonymous_list_item_type_is_checked() {
    let xsd = ANONYMOUS_ITEM_LIST;
    assert_valid(xsd, r#"<T xmlns="urn:t">0 512 1023</T>"#);
    assert_invalid(xsd, r#"<T xmlns="urn:t">0 512 1024</T>"#);
    assert_invalid(xsd, r#"<T xmlns="urn:t">-1 0 0</T>"#);
    assert_invalid(xsd, r#"<T xmlns="urn:t">1 2 x</T>"#);
    assert_invalid(xsd, r#"<T xmlns="urn:t">1 2</T>"#);
    assert_valid(xsd, r#"<C xmlns="urn:t">a b a</C>"#);
    assert_invalid(xsd, r#"<C xmlns="urn:t">a c</C>"#);
}

#[test]
fn anonymous_list_item_type_in_attributes() {
    let xsd = ANONYMOUS_ITEM_LIST;
    assert_valid(xsd, r#"<E xmlns="urn:t" v="1 2 3" w="9 0"/>"#);
    assert_invalid(xsd, r#"<E xmlns="urn:t" v="1 2 3000"/>"#);
    assert_invalid(xsd, r#"<E xmlns="urn:t" w="10"/>"#);
}
