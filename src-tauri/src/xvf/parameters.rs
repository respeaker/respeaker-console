// Parameter tables for reSpeaker XVF3800, organized by board variant.
// Ported from the per-PID variants of `xvf_host.py` (XMOS/Seeed reference
// host scripts).
//
// Different firmware PIDs expose slightly different command sets:
// - 0x001A          : AIC3104 codec level controls, onboard Mute button (GPI
//                     block, resid 36), USB direct output channels 3-6,
//                     GPO_READ_VALUES length 5
// - 0x001C..=0x0023 : AIC3104 codec level controls, USB direct output
//                     channels 3-6, GPO_READ_VALUES length 6, no GPI block
// - 0x0024          : no AIC3104 controls, no GPI block, no USB direct
//                     output channels 3-6, GPO_READ_VALUES length 5
//
// Everything else is shared and lives in `COMMON_PARAMETERS`. Variant-only
// commands (and the length-varying `GPO_READ_VALUES`) live in the per-variant
// `VARIANT_*_PARAMETERS` tables.
//
// Internal/test-only commands from the reference scripts
// (TEST_AEC_DISABLE_CONTROL, SPECIAL_CMD_AEC_*, AEC_FILTER_CMD_ABORT,
// PP_NL_MODEL_CMD_ABORT, PP_EQUALIZATION_CMD_ABORT, PP_MGSCALE) are
// deliberately not exposed.
//
// Each entry: (name, resid, cmdid, length, access, kind, description)
// - access: "ro" (read-only), "wo" (write-only), "rw" (read-write)
// - kind:   primitive data type name used for encoding / decoding payloads
//
// Unknown PIDs fall back to the union of all tables (see `find_for` /
// `for_variant` with `None`), matching the historical single-table behavior.

use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Parameter {
    pub name: &'static str,
    pub resid: u8,
    pub cmdid: u8,
    pub length: u16,
    pub access: &'static str,
    pub kind: &'static str,
    pub description: &'static str,
}

impl Parameter {
    pub fn is_readable(&self) -> bool {
        self.access == "ro" || self.access == "rw"
    }

    pub fn is_writable(&self) -> bool {
        self.access == "wo" || self.access == "rw"
    }
}

/// Board variant derived from the USB product ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum BoardVariant {
    /// PID 0x001A: AIC3104 codec, onboard Mute button (GPI block),
    /// USB direct output channels 3-6, 5 GPO pins.
    A,
    /// PID 0x001C..=0x0023: AIC3104 codec, USB direct output channels 3-6,
    /// 6 GPO pins, no GPI block.
    B,
    /// PID 0x0024: no AIC3104 controls, no GPI block, no USB direct output
    /// channels 3-6, 5 GPO pins.
    C,
}

impl BoardVariant {
    /// Map a USB product ID to a board variant. Returns `None` for PIDs we
    /// have not seen yet; callers should treat `None` as "union of all
    /// tables" (see module docs).
    pub fn from_pid(pid: u16) -> Option<BoardVariant> {
        match pid {
            0x001A => Some(BoardVariant::A),
            0x001C..=0x0023 => Some(BoardVariant::B),
            0x0024 => Some(BoardVariant::C),
            _ => None,
        }
    }

    /// Variant-specific parameter table (extras + length overrides).
    pub fn parameters(self) -> &'static [Parameter] {
        match self {
            BoardVariant::A => VARIANT_A_PARAMETERS,
            BoardVariant::B => VARIANT_B_PARAMETERS,
            BoardVariant::C => VARIANT_C_PARAMETERS,
        }
    }
}

macro_rules! p {
    ($name:literal, $resid:literal, $cmdid:literal, $length:literal, $access:literal, $kind:literal, $desc:literal) => {
        Parameter {
            name: $name,
            resid: $resid,
            cmdid: $cmdid,
            length: $length,
            access: $access,
            kind: $kind,
            description: $desc,
        }
    };
}

// Commands shared by every known variant.
pub static COMMON_PARAMETERS: &[Parameter] = &[
    // APPLICATION_SERVICER_RESID commands
    p!(
        "VERSION",
        48,
        0,
        3,
        "ro",
        "uint8",
        "Firmware version VERSION_MAJOR VERSION_MINOR VERSION_PATCH"
    ),
    p!("BLD_MSG", 48, 1, 50, "ro", "char", "Firmware build message"),
    p!("BLD_HOST", 48, 2, 30, "ro", "char", "CI build host details"),
    p!(
        "BLD_REPO_HASH",
        48,
        3,
        40,
        "ro",
        "char",
        "GIT hash of the sw_xvf3800 repo used to build the firmware"
    ),
    p!(
        "BLD_MODIFIED",
        48,
        4,
        6,
        "ro",
        "char",
        "Whether the firmware repo has been modified from the official release"
    ),
    p!(
        "BOOT_STATUS",
        48,
        5,
        3,
        "ro",
        "char",
        "Whether the firmware was booted via SPI or JTAG/FLASH"
    ),
    p!(
        "TEST_CORE_BURN",
        48,
        6,
        1,
        "rw",
        "uint8",
        "Enable core burn (internal testing only)"
    ),
    p!(
        "REBOOT",
        48,
        7,
        1,
        "wo",
        "uint8",
        "Set to any value to reboot the chip"
    ),
    p!(
        "USB_BIT_DEPTH",
        48,
        8,
        2,
        "rw",
        "uint8",
        "USB bit depth for UA variants"
    ),
    p!(
        "SAVE_CONFIGURATION",
        48,
        9,
        1,
        "wo",
        "uint8",
        "Save current configuration to flash"
    ),
    p!(
        "CLEAR_CONFIGURATION",
        48,
        10,
        1,
        "wo",
        "uint8",
        "Clear the current configuration and revert to defaults"
    ),
    // AEC_RESID commands
    p!("SHF_BYPASS", 33, 70, 1, "rw", "uint8", "AEC bypass"),
    p!(
        "AEC_NUM_MICS",
        33,
        71,
        1,
        "ro",
        "int32",
        "Number of microphone inputs into the AEC"
    ),
    p!(
        "AEC_NUM_FARENDS",
        33,
        72,
        1,
        "ro",
        "int32",
        "Number of farend inputs into the AEC"
    ),
    p!(
        "AEC_MIC_ARRAY_TYPE",
        33,
        73,
        1,
        "ro",
        "int32",
        "Microphone array type (1 - linear, 2 - squarecular)"
    ),
    p!(
        "AEC_MIC_ARRAY_GEO",
        33,
        74,
        12,
        "ro",
        "float",
        "Microphone array geometry (XYZ per mic, meters)"
    ),
    p!(
        "AEC_AZIMUTH_VALUES",
        33,
        75,
        4,
        "ro",
        "radians",
        "Azimuth values for beams (radians)"
    ),
    p!(
        "AEC_CURRENT_IDLE_TIME",
        33,
        77,
        1,
        "ro",
        "uint32",
        "AEC processing current idle time in 10ns ticks"
    ),
    p!(
        "AEC_MIN_IDLE_TIME",
        33,
        78,
        1,
        "ro",
        "uint32",
        "AEC processing minimum idle time in 10ns ticks"
    ),
    p!(
        "AEC_RESET_MIN_IDLE_TIME",
        33,
        79,
        1,
        "wo",
        "uint32",
        "Reset the AEC minimum idle time"
    ),
    p!(
        "AEC_SPENERGY_VALUES",
        33,
        80,
        4,
        "ro",
        "float",
        "Speech energy level per beam"
    ),
    p!(
        "AEC_FIXEDBEAMSAZIMUTH_VALUES",
        33,
        81,
        2,
        "rw",
        "radians",
        "Azimuth values for fixed-mode beams"
    ),
    p!(
        "AEC_FIXEDBEAMSELEVATION_VALUES",
        33,
        82,
        2,
        "rw",
        "radians",
        "Elevation for fixed-mode beams"
    ),
    p!(
        "AEC_FIXEDBEAMSGATING",
        33,
        83,
        1,
        "rw",
        "uint8",
        "Enable/disable gating for beams in fixed mode"
    ),
    p!(
        "AEC_AECPATHCHANGE",
        33,
        0,
        1,
        "ro",
        "int32",
        "AEC Path Change Detection. 0/1"
    ),
    p!(
        "AEC_HPFONOFF",
        33,
        1,
        1,
        "rw",
        "int32",
        "High-pass Filter on microphone signals. 0..4"
    ),
    p!(
        "AEC_AECSILENCELEVEL",
        33,
        2,
        2,
        "rw",
        "float",
        "Power threshold for signal detection in adaptive filter"
    ),
    p!(
        "AEC_AECCONVERGED",
        33,
        3,
        1,
        "ro",
        "int32",
        "Flag indicating whether AEC is converged. 0/1"
    ),
    p!(
        "AEC_AECEMPHASISONOFF",
        33,
        4,
        1,
        "rw",
        "int32",
        "Pre/de-emphasis filter for AEC. 0/1/2"
    ),
    p!(
        "AEC_FAR_EXTGAIN",
        33,
        5,
        1,
        "rw",
        "float",
        "External gain (dB) applied to far-end reference signals"
    ),
    p!(
        "AEC_PCD_COUPLINGI",
        33,
        6,
        1,
        "rw",
        "float",
        "Sensitivity parameter for PCD [0.0..1.0]"
    ),
    p!(
        "AEC_PCD_MINTHR",
        33,
        7,
        1,
        "rw",
        "float",
        "Minimum threshold value used in PCD"
    ),
    p!(
        "AEC_PCD_MAXTHR",
        33,
        8,
        1,
        "rw",
        "float",
        "Maximum threshold value used in PCD"
    ),
    p!(
        "AEC_RT60",
        33,
        9,
        1,
        "ro",
        "float",
        "Current RT60 estimate (seconds). Negative: invalid"
    ),
    p!(
        "AEC_ASROUTONOFF",
        33,
        35,
        1,
        "rw",
        "int32",
        "Automatic speech recognition output. 0/1"
    ),
    p!(
        "AEC_ASROUTGAIN",
        33,
        36,
        1,
        "rw",
        "float",
        "Fixed gain applied to ASR output"
    ),
    p!(
        "AEC_FIXEDBEAMSONOFF",
        33,
        37,
        1,
        "rw",
        "int32",
        "Enable/disable fixed focused beam mode. 0/1"
    ),
    p!(
        "AEC_FIXEDBEAMNOISETHR",
        33,
        38,
        2,
        "rw",
        "float",
        "Threshold for updating the noise canceller in fixed beam mode"
    ),
    // AUDIO_MGR_RESID commands
    p!(
        "AUDIO_MGR_MIC_GAIN",
        35,
        0,
        1,
        "rw",
        "float",
        "Audio Mgr pre SHF microphone gain"
    ),
    p!(
        "AUDIO_MGR_REF_GAIN",
        35,
        1,
        1,
        "rw",
        "float",
        "Audio Mgr pre SHF reference gain"
    ),
    p!(
        "AUDIO_MGR_CURRENT_IDLE_TIME",
        35,
        2,
        1,
        "ro",
        "int32",
        "Audio manager current idle time (10ns ticks)"
    ),
    p!(
        "AUDIO_MGR_MIN_IDLE_TIME",
        35,
        3,
        1,
        "ro",
        "int32",
        "Audio manager min idle time (10ns ticks)"
    ),
    p!(
        "AUDIO_MGR_RESET_MIN_IDLE_TIME",
        35,
        4,
        1,
        "wo",
        "int32",
        "Reset audio manager min idle time"
    ),
    p!(
        "MAX_CONTROL_TIME",
        35,
        5,
        1,
        "ro",
        "int32",
        "Audio manager max control time"
    ),
    p!(
        "RESET_MAX_CONTROL_TIME",
        35,
        6,
        1,
        "wo",
        "int32",
        "Reset audio manager max control time"
    ),
    p!(
        "I2S_CURRENT_IDLE_TIME",
        35,
        7,
        1,
        "ro",
        "int32",
        "I2S current idle time (10ns ticks)"
    ),
    p!(
        "I2S_MIN_IDLE_TIME",
        35,
        8,
        1,
        "ro",
        "int32",
        "I2S min idle time (10ns ticks)"
    ),
    p!(
        "I2S_RESET_MIN_IDLE_TIME",
        35,
        9,
        1,
        "wo",
        "int32",
        "I2S reset idle time"
    ),
    p!(
        "I2S_INPUT_PACKED",
        35,
        10,
        1,
        "rw",
        "uint8",
        "Expect packed input on I2S or USB channels"
    ),
    p!(
        "AUDIO_MGR_SELECTED_AZIMUTHS",
        35,
        11,
        2,
        "ro",
        "radians",
        "Processed DoA and auto-select beam DoA"
    ),
    p!(
        "AUDIO_MGR_SELECTED_CHANNELS",
        35,
        12,
        2,
        "rw",
        "uint8",
        "Selected channels for MUX_USER_CHOSEN_CHANNELS"
    ),
    p!(
        "AUDIO_MGR_OP_PACKED",
        35,
        13,
        2,
        "rw",
        "uint8",
        "Packing status for L and R output channels"
    ),
    p!(
        "AUDIO_MGR_OP_UPSAMPLE",
        35,
        14,
        2,
        "rw",
        "uint8",
        "Upsample status for L and R output channels"
    ),
    p!(
        "AUDIO_MGR_OP_L",
        35,
        15,
        2,
        "rw",
        "uint8",
        "Category and source for L output channel"
    ),
    p!(
        "AUDIO_MGR_OP_L_PK0",
        35,
        16,
        2,
        "rw",
        "uint8",
        "Category and source for first L channel source in packed mode"
    ),
    p!(
        "AUDIO_MGR_OP_L_PK1",
        35,
        17,
        2,
        "rw",
        "uint8",
        "Category and source for second L channel source in packed mode"
    ),
    p!(
        "AUDIO_MGR_OP_L_PK2",
        35,
        18,
        2,
        "rw",
        "uint8",
        "Category and source for third L channel source in packed mode"
    ),
    p!(
        "AUDIO_MGR_OP_R",
        35,
        19,
        2,
        "rw",
        "uint8",
        "Category and source for R output channel"
    ),
    p!(
        "AUDIO_MGR_OP_R_PK0",
        35,
        20,
        2,
        "rw",
        "uint8",
        "Category and source for first R channel source in packed mode"
    ),
    p!(
        "AUDIO_MGR_OP_R_PK1",
        35,
        21,
        2,
        "rw",
        "uint8",
        "Category and source for second R channel source in packed mode"
    ),
    p!(
        "AUDIO_MGR_OP_R_PK2",
        35,
        22,
        2,
        "rw",
        "uint8",
        "Category and source for third R channel source in packed mode"
    ),
    p!(
        "AUDIO_MGR_OP_ALL",
        35,
        23,
        12,
        "rw",
        "uint8",
        "Category and source for all L and R packed sources"
    ),
    p!(
        "I2S_INACTIVE",
        35,
        24,
        1,
        "ro",
        "uint8",
        "Whether the main audio loop is exchanging samples with I2S"
    ),
    p!(
        "AUDIO_MGR_FAR_END_DSP_ENABLE",
        35,
        25,
        1,
        "rw",
        "uint8",
        "Enable/disable far-end DSP"
    ),
    p!(
        "AUDIO_MGR_SYS_DELAY",
        35,
        26,
        1,
        "rw",
        "int32",
        "Delay (samples) applied to reference signal before SHF"
    ),
    p!(
        "I2S_DAC_DSP_ENABLE",
        35,
        27,
        1,
        "rw",
        "uint8",
        "Indicates if the DAC performs DSP on far-end reference"
    ),
    // GPO_SERVICER_RESID / LED commands.
    // GPO_READ_VALUES is NOT here: its length differs between variants, so it
    // lives in the per-variant tables.
    p!(
        "GPO_WRITE_VALUE",
        20,
        1,
        2,
        "wo",
        "uint8",
        "Set current logic level of a GPO pin"
    ),
    p!(
        "GPO_PORT_PIN_INDEX",
        20,
        2,
        2,
        "rw",
        "uint32",
        "GPO port index and pin index that following commands are directed to"
    ),
    p!(
        "GPO_PIN_VAL",
        20,
        3,
        3,
        "wo",
        "uint8",
        "Write one pin of a GPO port: port_index, pin_index, value"
    ),
    p!(
        "GPO_PIN_ACTIVE_LEVEL",
        20,
        4,
        1,
        "rw",
        "uint32",
        "Active level of the selected GPO port/pin. 1=ACTIVE_HIGH, 0=ACTIVE_LOW"
    ),
    p!(
        "LED_EFFECT",
        20,
        12,
        1,
        "rw",
        "uint8",
        "LED effect mode: 0=off, 1=breath, 2=rainbow, 3=single, 4=doa, 5=ring"
    ),
    p!(
        "LED_BRIGHTNESS",
        20,
        13,
        1,
        "rw",
        "uint8",
        "LED brightness for breath and rainbow modes"
    ),
    p!(
        "LED_GAMMIFY",
        20,
        14,
        1,
        "rw",
        "uint8",
        "Enable gamma correction: 0=disable, 1=enable"
    ),
    p!(
        "LED_SPEED",
        20,
        15,
        1,
        "rw",
        "uint8",
        "Effect speed for breath and rainbow modes"
    ),
    p!(
        "LED_COLOR",
        20,
        16,
        1,
        "rw",
        "uint32",
        "LED color for breath/single color modes (0xRRGGBB)"
    ),
    p!(
        "LED_DOA_COLOR",
        20,
        17,
        2,
        "rw",
        "uint32",
        "DoA colors: base, highlight"
    ),
    p!(
        "DOA_VALUE",
        20,
        18,
        2,
        "ro",
        "uint16",
        "DoA value [0..359] and VAD flag"
    ),
    p!(
        "LED_RING_COLOR",
        20,
        19,
        12,
        "rw",
        "uint32",
        "LED color per LED for ring mode"
    ),
    // PP_RESID commands
    p!(
        "PP_CURRENT_IDLE_TIME",
        17,
        70,
        1,
        "ro",
        "uint32",
        "PP processing current idle time in 10ns ticks"
    ),
    p!(
        "PP_MIN_IDLE_TIME",
        17,
        71,
        1,
        "ro",
        "uint32",
        "PP processing minimum idle time in 10ns ticks"
    ),
    p!(
        "PP_RESET_MIN_IDLE_TIME",
        17,
        72,
        1,
        "wo",
        "uint32",
        "Reset the PP minimum idle time"
    ),
    p!(
        "PP_AGCONOFF",
        17,
        10,
        1,
        "rw",
        "int32",
        "Automatic Gain Control. 0/1"
    ),
    p!(
        "PP_AGCMAXGAIN",
        17,
        11,
        1,
        "rw",
        "float",
        "Maximum AGC gain factor [1.0..1000.0]"
    ),
    p!(
        "PP_AGCDESIREDLEVEL",
        17,
        12,
        1,
        "rw",
        "float",
        "Target power level of the output signal"
    ),
    p!(
        "PP_AGCGAIN",
        17,
        13,
        1,
        "rw",
        "float",
        "Current AGC gain factor"
    ),
    p!(
        "PP_AGCTIME",
        17,
        14,
        1,
        "rw",
        "float",
        "Ramp-up/down time-constant"
    ),
    p!(
        "PP_AGCFASTTIME",
        17,
        15,
        1,
        "rw",
        "float",
        "Fast ramp-down time-constant"
    ),
    p!(
        "PP_AGCALPHAFASTGAIN",
        17,
        16,
        1,
        "rw",
        "float",
        "Gain threshold enabling fast alpha mode"
    ),
    p!(
        "PP_AGCALPHASLOW",
        17,
        17,
        1,
        "rw",
        "float",
        "Slow memory parameter for speech power"
    ),
    p!(
        "PP_AGCALPHAFAST",
        17,
        18,
        1,
        "rw",
        "float",
        "Fast memory parameter for speech power"
    ),
    p!(
        "PP_LIMITONOFF",
        17,
        19,
        1,
        "rw",
        "int32",
        "Limiter on communication output. 0/1"
    ),
    p!(
        "PP_LIMITPLIMIT",
        17,
        20,
        1,
        "rw",
        "float",
        "Maximum limiter power"
    ),
    p!(
        "PP_MIN_NS",
        17,
        21,
        1,
        "rw",
        "float",
        "Gain-floor for stationary noise suppression"
    ),
    p!(
        "PP_MIN_NN",
        17,
        22,
        1,
        "rw",
        "float",
        "Gain-floor for non-stationary noise suppression"
    ),
    p!(
        "PP_ECHOONOFF",
        17,
        23,
        1,
        "rw",
        "int32",
        "Echo suppression. 0/1"
    ),
    p!(
        "PP_GAMMA_E",
        17,
        24,
        1,
        "rw",
        "float",
        "Over-subtraction factor of echo (direct/early)"
    ),
    p!(
        "PP_GAMMA_ETAIL",
        17,
        25,
        1,
        "rw",
        "float",
        "Over-subtraction factor of echo (tail)"
    ),
    p!(
        "PP_GAMMA_ENL",
        17,
        26,
        1,
        "rw",
        "float",
        "Over-subtraction factor of non-linear echo"
    ),
    p!(
        "PP_NLATTENONOFF",
        17,
        27,
        1,
        "rw",
        "int32",
        "Non-Linear echo attenuation. 0/1"
    ),
    p!(
        "PP_NLAEC_MODE",
        17,
        28,
        1,
        "rw",
        "int32",
        "Non-Linear AEC training mode. 0/1/2"
    ),
    p!(
        "PP_FMIN_SPEINDEX",
        17,
        30,
        1,
        "rw",
        "float",
        "Minimum frequency used for double-talk detection"
    ),
    p!(
        "PP_DTSENSITIVE",
        17,
        31,
        1,
        "rw",
        "int32",
        "Tradeoff between echo suppression and doubletalk"
    ),
    p!(
        "PP_ATTNS_MODE",
        17,
        32,
        1,
        "rw",
        "int32",
        "Additional AGC reduction during non-speech. 0/1"
    ),
    p!(
        "PP_ATTNS_NOMINAL",
        17,
        33,
        1,
        "rw",
        "float",
        "Non-speech attenuation at nominal speech level"
    ),
    p!(
        "PP_ATTNS_SLOPE",
        17,
        34,
        1,
        "rw",
        "float",
        "Extra attenuation slope during non-speech"
    ),
];

// Commands only present on variant A (PID 0x001A).
pub static VARIANT_A_PARAMETERS: &[Parameter] = &[
    p!(
        "GPO_READ_VALUES",
        20,
        0,
        5,
        "ro",
        "uint8",
        "Get current logic level of all GPO pins"
    ),
    p!(
        "AIC3104_HP_LEVEL",
        48,
        11,
        1,
        "rw",
        "uint8",
        "AIC3104 headphone level [0..9]"
    ),
    p!(
        "AIC3104_LINEOUT_LEVEL",
        48,
        12,
        1,
        "rw",
        "uint8",
        "AIC3104 lineout level [0..9]"
    ),
    p!(
        "AUDIO_MGR_OP_CH3",
        35,
        28,
        2,
        "rw",
        "uint8",
        "Category and source for USB direct output channel 3"
    ),
    p!(
        "AUDIO_MGR_OP_CH4",
        35,
        29,
        2,
        "rw",
        "uint8",
        "Category and source for USB direct output channel 4"
    ),
    p!(
        "AUDIO_MGR_OP_CH5",
        35,
        30,
        2,
        "rw",
        "uint8",
        "Category and source for USB direct output channel 5"
    ),
    p!(
        "AUDIO_MGR_OP_CH6",
        35,
        31,
        2,
        "rw",
        "uint8",
        "Category and source for USB direct output channel 6"
    ),
    // IO_CONFIG_SERVICER_RESID (GPI / onboard Mute button)
    p!(
        "GPI_READ_VALUES",
        36,
        0,
        3,
        "ro",
        "uint8",
        "Current logic level of all GPI pins (Mute button, X1D13, X1D34)"
    ),
    p!(
        "GPI_INDEX",
        36,
        1,
        1,
        "rw",
        "uint8",
        "Pin index for subsequent GPI commands. 0 = onboard Mute button"
    ),
    p!(
        "GPI_EVENT_CONFIG",
        36,
        2,
        1,
        "rw",
        "uint8",
        "Event config for the selected pin: 0=None, 1=Falling, 2=Rising, 3=Both"
    ),
    p!(
        "GPI_ACTIVE_LEVEL",
        36,
        3,
        1,
        "rw",
        "uint8",
        "Active level for the selected pin"
    ),
    p!(
        "GPI_VALUE",
        36,
        4,
        1,
        "ro",
        "uint8",
        "Current logic level of the selected GPI pin (1 = active)"
    ),
    p!(
        "GPI_EVENT_PENDING",
        36,
        5,
        1,
        "ro",
        "uint8",
        "Read and clear the pending event for the selected GPI pin"
    ),
    p!(
        "GPI_VALUE_ALL",
        36,
        6,
        1,
        "ro",
        "uint32",
        "Active-state bitmap for all GPI pins (bit n = pin n)"
    ),
    p!(
        "GPI_EVENT_PENDING_ALL",
        36,
        7,
        1,
        "ro",
        "uint32",
        "Read and clear the pending-event bitmap for all GPI pins"
    ),
    p!(
        "MUTE_FUNCTION_ENABLE",
        36,
        8,
        1,
        "rw",
        "uint8",
        "Enable/disable the built-in Mute action: 0=disabled, 1=enabled"
    ),
];

// Commands only present on variant B (PID 0x001C..=0x0023).
pub static VARIANT_B_PARAMETERS: &[Parameter] = &[
    p!(
        "GPO_READ_VALUES",
        20,
        0,
        6,
        "ro",
        "uint8",
        "Get current logic level of all GPO pins"
    ),
    p!(
        "AIC3104_HP_LEVEL",
        48,
        11,
        1,
        "rw",
        "uint8",
        "AIC3104 headphone level [0..9]"
    ),
    p!(
        "AIC3104_LINEOUT_LEVEL",
        48,
        12,
        1,
        "rw",
        "uint8",
        "AIC3104 lineout level [0..9]"
    ),
    p!(
        "AUDIO_MGR_OP_CH3",
        35,
        28,
        2,
        "rw",
        "uint8",
        "Category and source for USB direct output channel 3"
    ),
    p!(
        "AUDIO_MGR_OP_CH4",
        35,
        29,
        2,
        "rw",
        "uint8",
        "Category and source for USB direct output channel 4"
    ),
    p!(
        "AUDIO_MGR_OP_CH5",
        35,
        30,
        2,
        "rw",
        "uint8",
        "Category and source for USB direct output channel 5"
    ),
    p!(
        "AUDIO_MGR_OP_CH6",
        35,
        31,
        2,
        "rw",
        "uint8",
        "Category and source for USB direct output channel 6"
    ),
];

// Commands only present on variant C (PID 0x0024).
pub static VARIANT_C_PARAMETERS: &[Parameter] = &[p!(
    "GPO_READ_VALUES",
    20,
    0,
    5,
    "ro",
    "uint8",
    "Get current logic level of all GPO pins"
)];

/// Look up a parameter by name (case-insensitive).
///
/// - `Some(variant)`: search the variant's own table first (so its
///   `GPO_READ_VALUES` length wins), then the common table.
/// - `None`: search all tables and return the first match. This is the
///   union fallback used for unknown PIDs and for device-less lookups.
pub fn find_for(variant: Option<BoardVariant>, name: &str) -> Option<&'static Parameter> {
    fn find_in(table: &'static [Parameter], name: &str) -> Option<&'static Parameter> {
        table.iter().find(|p| p.name.eq_ignore_ascii_case(name))
    }

    match variant {
        Some(v) => find_in(v.parameters(), name).or_else(|| find_in(COMMON_PARAMETERS, name)),
        None => [
            VARIANT_A_PARAMETERS,
            VARIANT_B_PARAMETERS,
            VARIANT_C_PARAMETERS,
            COMMON_PARAMETERS,
        ]
        .iter()
        .find_map(|table| find_in(table, name)),
    }
}

/// Union-mode lookup by name. Equivalent to `find_for(None, name)`.
pub fn find(name: &str) -> Option<&'static Parameter> {
    find_for(None, name)
}

/// List the parameters available for a board variant.
///
/// - `Some(variant)`: variant table followed by the common table.
/// - `None`: union of every table, de-duplicated by name (the first
///   occurrence wins, so `GPO_READ_VALUES` reports the length-5 variant).
pub fn for_variant(variant: Option<BoardVariant>) -> Vec<&'static Parameter> {
    match variant {
        Some(v) => v
            .parameters()
            .iter()
            .chain(COMMON_PARAMETERS.iter())
            .collect(),
        None => {
            let mut out: Vec<&'static Parameter> = Vec::new();
            for table in [
                VARIANT_A_PARAMETERS,
                VARIANT_B_PARAMETERS,
                VARIANT_C_PARAMETERS,
                COMMON_PARAMETERS,
            ] {
                for param in table {
                    if !out.iter().any(|existing| existing.name == param.name) {
                        out.push(param);
                    }
                }
            }
            out
        }
    }
}

pub fn response_length(param: &Parameter) -> usize {
    // 1 byte of status followed by N elements of the parameter data type.
    let per = match param.kind {
        "uint8" | "char" => 1,
        "uint16" => 2,
        "float" | "radians" | "uint32" | "int32" => 4,
        _ => 4,
    };
    1 + (param.length as usize) * per
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pid_mapping() {
        assert_eq!(BoardVariant::from_pid(0x001A), Some(BoardVariant::A));
        assert_eq!(BoardVariant::from_pid(0x001C), Some(BoardVariant::B));
        assert_eq!(BoardVariant::from_pid(0x0023), Some(BoardVariant::B));
        assert_eq!(BoardVariant::from_pid(0x0024), Some(BoardVariant::C));
        assert_eq!(BoardVariant::from_pid(0x001B), None);
        assert_eq!(BoardVariant::from_pid(0x0025), None);
    }

    #[test]
    fn gpo_read_values_length_per_variant() {
        assert_eq!(find_for(Some(BoardVariant::A), "GPO_READ_VALUES").unwrap().length, 5);
        assert_eq!(find_for(Some(BoardVariant::B), "GPO_READ_VALUES").unwrap().length, 6);
        assert_eq!(find_for(Some(BoardVariant::C), "GPO_READ_VALUES").unwrap().length, 5);
        // Union fallback keeps the first (length 5) definition.
        assert_eq!(find_for(None, "GPO_READ_VALUES").unwrap().length, 5);
    }

    #[test]
    fn variant_specific_commands() {
        // GPI block only on A
        assert!(find_for(Some(BoardVariant::A), "GPI_READ_VALUES").is_some());
        assert!(find_for(Some(BoardVariant::B), "GPI_READ_VALUES").is_none());
        assert!(find_for(Some(BoardVariant::C), "GPI_READ_VALUES").is_none());
        // AIC3104 on A and B, not C
        assert!(find_for(Some(BoardVariant::A), "AIC3104_HP_LEVEL").is_some());
        assert!(find_for(Some(BoardVariant::B), "AIC3104_HP_LEVEL").is_some());
        assert!(find_for(Some(BoardVariant::C), "AIC3104_HP_LEVEL").is_none());
        // USB direct output channels on A and B, not C
        assert!(find_for(Some(BoardVariant::A), "AUDIO_MGR_OP_CH3").is_some());
        assert!(find_for(Some(BoardVariant::B), "AUDIO_MGR_OP_CH6").is_some());
        assert!(find_for(Some(BoardVariant::C), "AUDIO_MGR_OP_CH3").is_none());
        // Everything is reachable via the union fallback.
        assert!(find_for(None, "GPI_READ_VALUES").is_some());
        assert!(find_for(None, "AUDIO_MGR_OP_CH6").is_some());
        // Common commands resolve for every variant.
        for v in [BoardVariant::A, BoardVariant::B, BoardVariant::C] {
            assert!(find_for(Some(v), "VERSION").is_some());
            assert!(find_for(Some(v), "AUDIO_MGR_OP_ALL").is_some());
        }
    }

    #[test]
    fn for_variant_lists_have_no_duplicate_names() {
        for v in [None, Some(BoardVariant::A), Some(BoardVariant::B), Some(BoardVariant::C)] {
            let list = for_variant(v);
            let mut names: Vec<&str> = list.iter().map(|p| p.name).collect();
            names.sort_unstable();
            names.dedup();
            assert_eq!(names.len(), list.len(), "duplicate names for {:?}", v);
        }
    }
}
