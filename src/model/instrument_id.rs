use num_enum::IntoPrimitive;
use num_enum::TryFromPrimitive;
use pyo3::PyTypeInfo;
use pyo3::pyclass;
use pyo3::pymethods;
use serde::Deserialize;
use serde::Serialize;
use strum::AsRefStr;
use strum::Display;
use strum::EnumIter;
use strum::EnumString;
use strum::IntoEnumIterator;
use variant_count::VariantCount;

#[pyclass(module = "project.rust", from_py_object, str)]
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    Display,
    AsRefStr,
    Serialize,
    Deserialize,
    Default,
    EnumIter,
    EnumString,
    TryFromPrimitive,
    IntoPrimitive,
    VariantCount,
)]
#[repr(u8)]
pub enum InstrumentId {
    ALI,
    AP,
    BPA,
    BOA,
    BR6,
    BRE,
    BTC,
    CAA,
    CCA,
    CB,
    CLA,
    CN,
    CNA,
    CPA,
    CTA,
    DB,
    DD,
    DAA,
    DG,
    DL,
    DSX,
    DXA,
    EB,
    EMD,
    ENQ,
    EP,
    ESB,
    ETHR,
    EUA,
    FBTP,
    FCA,
    FGBX,
    FEF,
    FKLI,
    FOAT,
    FSMX,
    FSTA,
    FSTE,
    FSTI,
    FSTL,
    FSTO,
    FSTS,
    FTI,
    FVAA,
    #[default]
    FVS,
    FXXP,
    GLA,
    GCA,
    GDC,
    HHI,
    HRC,
    HOA,
    HSI,
    HXS,
    IB,
    ISP,
    JGB,
    JNK,
    JTPX,
    JYA,
    K10B,
    KCA,
    KOS,
    KQI,
    KWA,
    LHA,
    LRC,
    MPO,
    MXA,
    NEA,
    NGA,
    OJA,
    OTA,
    PAA,
    PIL,
    PM,
    PLA,
    PV,
    PZ,
    QFA,
    QGA,
    QC,
    QOA,
    QPA,
    QW,
    RBA,
    RCA,
    RTY,
    SAA,
    SBA,
    SFA,
    SIA,
    SMA,
    SSA,
    STH,
    STU,
    SW,
    TNA,
    TP,
    TWN,
    TUAA,
    TYAA,
    ULAA,
    USAA,
    UX,
    VX,
    WHA,
    WR,
    Y2,
    YM,
    YR,
    ZFT,
    ZG,
    ZUC,
    ZUI,
    ZUW,
}

#[pymethods]
impl InstrumentId {
    pub fn as_str(&self) -> &str {
        self.as_ref()
    }

    #[staticmethod]
    pub fn all() -> Vec<InstrumentId> {
        Self::iter().collect()
    }

    pub fn __repr__(&self) -> String {
        format!("{}({})", <Self as PyTypeInfo>::NAME, self)
    }
}
