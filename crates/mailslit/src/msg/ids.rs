//! The numbers of the properties this library reads ([MS-OXPROPS]).

/// `PidTagImportance`
pub const IMPORTANCE: u16 = 0x0017;
/// `PidTagMessageClass`
pub const MESSAGE_CLASS: u16 = 0x001A;
/// `PidTagSubject`
pub const SUBJECT: u16 = 0x0037;
/// `PidTagClientSubmitTime`
pub const CLIENT_SUBMIT_TIME: u16 = 0x0039;
/// `PidTagTransportMessageHeaders`
pub const TRANSPORT_MESSAGE_HEADERS: u16 = 0x007D;
/// `PidTagRecipientType`
pub const RECIPIENT_TYPE: u16 = 0x0C15;
/// `PidTagSenderName`
pub const SENDER_NAME: u16 = 0x0C1A;
/// `PidTagMessageDeliveryTime`
pub const MESSAGE_DELIVERY_TIME: u16 = 0x0E06;
/// `PidTagMessageFlags`
pub const MESSAGE_FLAGS: u16 = 0x0E07;
/// `PidTagBody`
pub const BODY: u16 = 0x1000;
/// `PidTagRtfCompressed`
pub const RTF_COMPRESSED: u16 = 0x1009;
/// `PidTagHtml`
pub const HTML: u16 = 0x1013;
/// `PidTagInternetMessageId`
pub const INTERNET_MESSAGE_ID: u16 = 0x1035;
/// `PidTagInReplyToId`
pub const IN_REPLY_TO_ID: u16 = 0x1042;
/// `PidTagDisplayName`
pub const DISPLAY_NAME: u16 = 0x3001;
/// `PidTagEmailAddress`
pub const EMAIL_ADDRESS: u16 = 0x3003;
/// `PidTagStoreSupportMask`
pub const STORE_SUPPORT_MASK: u16 = 0x340D;
/// `PidTagAttachDataBinary`, `PidTagAttachDataObject`
pub const ATTACH_DATA: u16 = 0x3701;
/// `PidTagAttachExtension`
pub const ATTACH_EXTENSION: u16 = 0x3703;
/// `PidTagAttachFilename`
pub const ATTACH_FILENAME: u16 = 0x3704;
/// `PidTagAttachMethod`
pub const ATTACH_METHOD: u16 = 0x3705;
/// `PidTagAttachLongFilename`
pub const ATTACH_LONG_FILENAME: u16 = 0x3707;
/// `PidTagAttachMimeTag`
pub const ATTACH_MIME_TAG: u16 = 0x370E;
/// `PidTagAttachContentId`
pub const ATTACH_CONTENT_ID: u16 = 0x3712;
/// `PidTagSmtpAddress`
pub const SMTP_ADDRESS: u16 = 0x39FE;
/// `PidTagMessageCodepage`
pub const MESSAGE_CODEPAGE: u16 = 0x3FFD;
/// `PidTagSenderSmtpAddress`
pub const SENDER_SMTP_ADDRESS: u16 = 0x5D01;
/// `PidTagAttachmentHidden`
pub const ATTACHMENT_HIDDEN: u16 = 0x7FFE;
