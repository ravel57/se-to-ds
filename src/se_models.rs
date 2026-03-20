use serde::Deserialize;
use serde::Serialize;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Root {
	#[serde(rename = "SendEMailActivityDefinition")]
	send_e_mail_activity_definition: SendEMailActivityDefinition,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SendEMailActivityDefinition {
	#[serde(rename = "Header")]
	header: Header,

	#[serde(rename = "ReferredDocuments")]
	referred_documents: ReferredDocuments,

	#[serde(rename = "MailMessage")]
	mail_message: MailMessage,

	#[serde(rename = "DocumentCulture")]
	document_culture: DocumentCulture,

	#[serde(rename = "_ReferenceName")]
	reference_name: String,

	#[serde(rename = "_xmlns")]
	xmlns: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DocumentCulture {
	#[serde(rename = "DocumentID")]
	document_id: String,

	#[serde(rename = "XPath")]
	x_path: String,

	#[serde(rename = "Alias")]
	alias: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Header {
	#[serde(rename = "DisplayName")]
	display_name: Description,

	#[serde(rename = "Description")]
	description: Description,

	#[serde(rename = "Documentation")]
	documentation: String,

	#[serde(rename = "SkipTracing")]
	skip_tracing: String,

	#[serde(rename = "AuditBusinessData")]
	audit_business_data: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Description {
	#[serde(rename = "MnemonicId")]
	mnemonic_id: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MailMessage {
	#[serde(rename = "MailTo")]
	mail_to: MailTo,

	#[serde(rename = "Subject")]
	subject: String,

	#[serde(rename = "BodyTemplateXslt")]
	body_template_xslt: BodyTemplateXslt,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BodyTemplateXslt {
	#[serde(rename = "Mode")]
	mode: String,

	#[serde(rename = "Source")]
	source: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MailTo {
	#[serde(rename = "DocumentAddress")]
	document_address: DocumentAddress,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DocumentAddress {
	#[serde(rename = "DocumentID")]
	document_id: String,

	#[serde(rename = "XPath")]
	x_path: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ReferredDocuments {
	#[serde(rename = "ReferredDocument")]
	referred_document: Vec<ReferredDocument>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ReferredDocument {
	#[serde(rename = "_ReferenceName")]
	reference_name: String,

	#[serde(rename = "_Access")]
	access: String,
}