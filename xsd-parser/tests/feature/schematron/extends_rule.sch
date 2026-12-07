<?xml version="1.0" encoding="UTF-8"?>
<schema xmlns="http://purl.oclc.org/dsdl/schematron">
  <pattern>
    <rule id="base" abstract="true">
      <assert test="true()">always</assert>
    </rule>
    <rule context="root">
      <extends rule="base"/>
    </rule>
  </pattern>
</schema>
