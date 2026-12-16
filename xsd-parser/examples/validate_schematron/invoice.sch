<?xml version="1.0" encoding="UTF-8"?>
<schema xmlns="http://purl.oclc.org/dsdl/schematron" queryBinding="xslt2">
    <title>Rules for a small invoice</title>

    <pattern>
        <rule context="/invoice">
            <assert id="total" test="sum(line/@amount) = xs:decimal(@total)">
                The total is <value-of select="@total"/>, but the lines add up to <value-of select="sum(line/@amount)"/>.
            </assert>
            <assert id="lines" test="line">An invoice needs at least one line.</assert>
        </rule>

        <rule context="line">
            <report id="free" flag="warning" test="@amount = 0">Line <value-of select="@id"/> costs nothing.</report>
        </rule>
    </pattern>
</schema>
