<?xml version="1.0" encoding="UTF-8"?>
<schema xmlns="http://purl.oclc.org/dsdl/schematron" queryBinding="xslt2">
  <ns prefix="a" uri="urn:example:a"/>
  <ns prefix="b" uri="urn:example:b"/>
  <pattern id="first">
    <rule context="a:root">
      <let name="x" value="1"/>
      <let name="y" value="$x + 1"/>
      <assert test="$y = 2">y is two</assert>
      <report test="$y = 3">y is three</report>
    </rule>
  </pattern>
  <pattern id="second">
    <rule context="b:item">
      <assert test="@id">an item has an id</assert>
    </rule>
  </pattern>
</schema>
