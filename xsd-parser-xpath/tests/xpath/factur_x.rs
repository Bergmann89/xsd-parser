//! Real Factur-X Schematron assertions, each checked on a valid example and a manipulated copy.

use std::error::Error;
use std::fs::read_to_string;

use roxmltree::Document;
use xsd_parser_xpath::{DynamicContext, Expr, Program, RoxNode};

use crate::utils::factur_x_context;

const EXAMPLES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../xsd-parser/tests/schema/factur_x/examples"
);

/// Checks `test` on the valid `file` and on a copy where `manipulation.0` is replaced.
macro_rules! assert_rule {
    ($file:expr, $context:expr, $test:expr, $manipulation:expr $(,)?) => {{
        let (file, test, (from, to)) = ($file, $test, $manipulation);
        let xml = load(file)?;
        assert!(
            check(&xml, $context, test)?.into_iter().all(|ok| ok),
            "valid {file} fails `{test}`"
        );

        assert_eq!(
            xml.matches(from).count(),
            1,
            "manipulation target in {file}"
        );
        let broken = xml.replace(from, to);
        assert!(
            check(&broken, $context, test)?.into_iter().any(|ok| !ok),
            "manipulated {file} passes `{test}`"
        );
    }};
}

/// MINIMUM, BR-CO-26: the seller needs an identifier.
#[test]
fn br_co_26() -> Result<(), Box<dyn Error>> {
    assert_rule!(
        "minimum.xml",
        "//ram:SellerTradeParty",
        "(ram:ID) or (ram:GlobalID) or (ram:SpecifiedLegalOrganization/ram:ID) or (ram:SpecifiedTaxRegistration/ram:ID[@schemeID='VA'])",
        (r#"schemeID="VA">DE123456789"#, r#"schemeID="XX">DE123456789"#),
    );

    Ok(())
}

/// MINIMUM, BR-CO-09: VAT identifiers start with an ISO 3166-1 country code.
#[test]
fn br_co_09() -> Result<(), Box<dyn Error>> {
    assert_rule!(
        "minimum.xml",
        "//ram:SpecifiedTaxRegistration/ram:ID[@schemeID='VA']",
        "contains(' 1A AD AE AF AG AI AL AM AN AO AQ AR AS AT AU AW AX AZ BA BB BD BE BF BG BH BI BL BJ BM BN BO BQ BR BS BT BV BW BY BZ CA CC CD CF CG CH CI CK CL CM CN CO CR CU CV CW CX CY CZ DE DJ DK DM DO DZ EC EE EG EH EL ER ES ET FI FJ FK FM FO FR GA GB GD GE GF GG GH GI GL GM GN GP GQ GR GS GT GU GW GY HK HM HN HR HT HU ID IE IL IM IN IO IQ IR IS IT JE JM JO JP KE KG KH KI KM KN KP KR KW KY KZ LA LB LC LI LK LR LS LT LU LV LY MA MC MD ME MF MG MH MK ML MM MN MO MP MQ MR MS MT MU MV MW MX MY MZ NA NC NE NF NG NI NL NO NP NR NU NZ OM PA PE PF PG PH PK PL PM PN PR PS PT PW PY QA RE RO RS RU RW SA SB SC SD SE SG SH SI SJ SK SL SM SN SO SR ST SV SX SY SZ TC TD TF TG TH TJ TK TL TM TN TO TR TT TV TW TZ UA UG UM US UY UZ VA VC VE VG VI VN VU WF WS XI YE YT ZA ZM ZW ', concat(' ', substring(.,1,2), ' '))",
        (">DE123456789<", ">QQ123456789<"),
    );

    Ok(())
}

/// MINIMUM, BR-DEC-12: at most two decimals for the total without VAT.
#[test]
fn br_dec_12() -> Result<(), Box<dyn Error>> {
    assert_rule!(
        "minimum.xml",
        "//ram:SpecifiedTradeSettlementHeaderMonetarySummation",
        "string-length(substring-after(ram:TaxBasisTotalAmount,'.'))<=2",
        (
            "<ram:TaxBasisTotalAmount>198.00<",
            "<ram:TaxBasisTotalAmount>198.001<"
        ),
    );

    Ok(())
}

/// MINIMUM, BR-DEC-13: untyped `. * 100` is double arithmetic, `.` is compared as double.
#[test]
fn br_dec_13() -> Result<(), Box<dyn Error>> {
    assert_rule!(
        "minimum.xml",
        "//ram:SpecifiedTradeSettlementHeaderMonetarySummation",
        "not(ram:TaxTotalAmount) or ram:TaxTotalAmount[(@currencyID =/rsm:CrossIndustryInvoice/rsm:SupplyChainTradeTransaction/ram:ApplicableHeaderTradeSettlement/ram:InvoiceCurrencyCode and . = round(. * 100) div 100) or not (@currencyID =/rsm:CrossIndustryInvoice/rsm:SupplyChainTradeTransaction/ram:ApplicableHeaderTradeSettlement/ram:InvoiceCurrencyCode)]",
        (r#"currencyID="EUR">37.62<"#, r#"currencyID="EUR">37.625<"#),
    );

    Ok(())
}

/// EN16931, BR-CO-10: header line total equals the sum of the line totals.
#[test]
fn br_co_10() -> Result<(), Box<dyn Error>> {
    assert_rule!(
        "en16931.xml",
        "//ram:SpecifiedTradeSettlementHeaderMonetarySummation",
        "xs:decimal(ram:LineTotalAmount) = round(xs:decimal(sum(../../ram:IncludedSupplyChainTradeLineItem/ram:SpecifiedLineTradeSettlement/ram:SpecifiedTradeSettlementLineMonetarySummation/ram:LineTotalAmount)) * xs:decimal(100)) div xs:decimal(100)",
        ("<ram:LineTotalAmount>473.00<", "<ram:LineTotalAmount>474.00<"),
    );

    Ok(())
}

/// EN16931, BR-CO-13: total without VAT = line total - allowances + charges.
#[test]
fn br_co_13() -> Result<(), Box<dyn Error>> {
    assert_rule!(
        "en16931.xml",
        "//ram:SpecifiedTradeSettlementHeaderMonetarySummation",
        "(xs:decimal(ram:TaxBasisTotalAmount) = round((xs:decimal(ram:LineTotalAmount) - xs:decimal(ram:AllowanceTotalAmount) + xs:decimal(ram:ChargeTotalAmount)) *10 * 10) div 100) or \n    ((xs:decimal(ram:TaxBasisTotalAmount) = round((xs:decimal(ram:LineTotalAmount) - xs:decimal(ram:AllowanceTotalAmount)) *10 * 10) div 100)  and not (ram:ChargeTotalAmount)) or \n    ((xs:decimal(ram:TaxBasisTotalAmount) = round((xs:decimal(ram:LineTotalAmount) + xs:decimal(ram:ChargeTotalAmount)) *10 * 10) div 100)  and not (ram:AllowanceTotalAmount)) or \n    ((xs:decimal(ram:TaxBasisTotalAmount) = round((xs:decimal(ram:LineTotalAmount))  *10 * 10) div 100) and not (ram:ChargeTotalAmount) and not (ram:AllowanceTotalAmount))",
        ("<ram:TaxBasisTotalAmount>473.00<", "<ram:TaxBasisTotalAmount>473.50<"),
    );

    Ok(())
}

fn load(file: &str) -> Result<String, Box<dyn Error>> {
    Ok(read_to_string(format!("{EXAMPLES}/{file}"))?)
}

/// Evaluates `test` for every node matched by the rule `context`, like a Schematron rule.
fn check(xml: &str, context: &str, test: &str) -> Result<Vec<bool>, Box<dyn Error>> {
    let doc = Document::parse(xml)?;
    let ctx = factur_x_context();
    let context = Program::compile(&Expr::parse(context)?, &ctx)?;
    let test = Program::compile(&Expr::parse(test)?, &ctx)?;
    let result = context.evaluate(&DynamicContext::new(RoxNode::root(&doc)))?;
    let nodes: Vec<RoxNode<'_, '_>> = result.nodes().collect();
    if nodes.is_empty() {
        return Err("rule context matched nothing".into());
    }

    nodes
        .into_iter()
        .map(|node| {
            Ok(test
                .evaluate(&DynamicContext::new(node))?
                .effective_boolean_value()?)
        })
        .collect()
}
