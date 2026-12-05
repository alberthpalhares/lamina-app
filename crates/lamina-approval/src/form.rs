//! Formulário e validação da caixa de aprovação do cliente (specs AC e AH).

use lamina_core::Project;
use lamina_editor::Human;
use lamina_export::{
    ApprovalHtml, ApprovalOptions, WHATSAPP_START, clean_whatsapp, client_name_problem,
    email_problem, outputs_problem, parse_range, watermark_problem, whatsapp_display,
};

use crate::store::PhotographerData;

/// Os campos da caixa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalForm {
    pub jpg: bool,
    pub html: bool,
    pub all_spreads: bool,
    /// Só vale para o JPG, como o número.
    pub range: String,
    pub number: bool,
    pub watermark_on: bool,
    pub watermark_text: String,
    /// O nome que o cliente vê: começa com o nome do álbum, e só o HTML o usa.
    pub client_name: String,
    /// Como foi digitado; a caixa mostra ao lado como ficou ([`lamina_export::whatsapp_display`]).
    pub whatsapp: String,
    pub email: String,
}

/// O que marcar em cada campo. A mensagem é a da spec, sem o detalhe técnico.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ApprovalProblems {
    pub outputs: Option<String>,
    pub range: Option<String>,
    pub watermark: Option<String>,
    pub name: Option<String>,
    pub whatsapp: Option<String>,
    pub email: Option<String>,
}

impl ApprovalProblems {
    /// Nada a marcar: "Gerar arquivos" fica disponível.
    pub fn is_clear(&self) -> bool {
        *self == ApprovalProblems::default()
    }
}

impl ApprovalForm {
    /// A caixa ao abrir: as duas saídas ligadas, o álbum inteiro e o que o fotógrafo usou por último.
    pub fn new(data: &PhotographerData, project: &Project) -> Self {
        ApprovalForm {
            jpg: true,
            html: true,
            all_spreads: true,
            range: String::new(),
            number: true,
            watermark_on: data.watermark_on,
            watermark_text: data.watermark_text.clone(),
            client_name: project.name.clone(),
            whatsapp: if data.whatsapp.trim().is_empty() {
                WHATSAPP_START.to_owned()
            } else {
                data.whatsapp.clone()
            },
            email: data.email.clone(),
        }
    }

    /// O que cada campo reclama. Campo de uma saída desligada não reclama de nada.
    pub fn problems(&self, project: &Project) -> ApprovalProblems {
        let text = |problem: Option<&str>| problem.map(str::to_owned);
        let mut problems = ApprovalProblems {
            outputs: text(outputs_problem(project, self.jpg, self.html)),
            ..ApprovalProblems::default()
        };
        if self.jpg && !self.all_spreads {
            problems.range = parse_range(self.range.trim(), project.spreads.len())
                .err()
                .map(|e| lamina_export::ExportError::human(&e).title);
        }
        if self.watermark_on {
            problems.watermark = watermark_problem(&self.watermark_text);
        }
        if self.html {
            problems.name = text(client_name_problem(&self.client_name));
            problems.whatsapp = text(clean_whatsapp(&self.whatsapp).err());
            problems.email = text(email_problem(&self.email));
        }
        problems
    }

    /// As opções da geração, com os campos já conferidos por [`ApprovalForm::problems`].
    pub fn options(&self, overwrite: bool) -> ApprovalOptions {
        let filled = |text: &str| Some(text.trim().to_owned()).filter(|t| !t.is_empty());
        ApprovalOptions {
            range: (self.jpg && !self.all_spreads).then(|| self.range.trim().to_owned()),
            number: self.number,
            watermark: self
                .watermark_on
                .then(|| filled(&self.watermark_text))
                .flatten(),
            overwrite,
            jpg: self.jpg,
            html: self.html.then(|| ApprovalHtml {
                name: self.client_name.trim().to_owned(),
                whatsapp: clean_whatsapp(&self.whatsapp).ok().flatten(),
                email: filled(&self.email),
            }),
        }
    }

    /// Como o número ficou, para a caixa mostrar ao lado do campo; vazio sem número ou com erro.
    pub fn whatsapp_shown(&self) -> String {
        clean_whatsapp(&self.whatsapp)
            .ok()
            .flatten()
            .map_or_else(String::new, |clean| whatsapp_display(&clean))
    }

    /// O que fica guardado depois de gerar com sucesso, como foi digitado.
    pub fn data(&self) -> PhotographerData {
        PhotographerData {
            watermark_on: self.watermark_on,
            watermark_text: self.watermark_text.clone(),
            // Só o código do país, como o campo abre, não é um número.
            whatsapp: if clean_whatsapp(&self.whatsapp) == Ok(None) {
                String::new()
            } else {
                self.whatsapp.clone()
            },
            email: self.email.clone(),
        }
    }
}
