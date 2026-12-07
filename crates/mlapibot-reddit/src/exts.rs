use mlapibot_analysis::{Context, Url, parse_url};
use mlapibot_common::{Detection, Words};
use roux::{api::submission::SubmissionDataMediaMetadata, models::LatestComment};

use crate::Submission;

pub trait SubmissionExt {
    fn has_unknown_media(&self) -> bool;
    fn get_misc_links(&self) -> Vec<Url>;
}

impl SubmissionExt for Submission {
    fn has_unknown_media(&self) -> bool {
        if let Some(metadata) = self.media_metadata() {
            for value in metadata.values() {
                match value {
                    roux::api::submission::SubmissionDataMediaMetadata::Unknown => return true,
                    _ => (),
                }
            }
        }
        false
    }

    fn get_misc_links(&self) -> Vec<Url> {
        let mut fixed_urls = Vec::new();

        if self.is_self() {
            // do nothing, this is handled by the `body` passed in
        } else if let Some(gallery) = self.gallery_data() {
            if let Some(metadata) = self.media_metadata() {
                for img in &gallery.items {
                    if let Some(meta) = metadata.get(&img.media_id) {
                        match meta {
                            SubmissionDataMediaMetadata::Image { s, .. } => {
                                if let Some(url) = parse_url(&s.u) {
                                    fixed_urls.push(url);
                                } else {
                                    eprintln!("Invalid url: {meta:?}");
                                }
                            }
                            SubmissionDataMediaMetadata::RedditVideo { .. } => (),
                            SubmissionDataMediaMetadata::AnimatedImage { .. } => (),
                            SubmissionDataMediaMetadata::Unknown => (),
                        }
                    } else {
                        eprintln!("Gallery item not present: {img:?}");
                    }
                }
            }
        } else if self.is_video() {
            // do nothing
        } else if let Some(link) = self.url() {
            // finally, it is a link
            if let Some(url) = parse_url(link) {
                fixed_urls.push(url);
            }
        }

        fixed_urls
    }
}

pub trait DetectionExt {
    fn get_markdown(&self, ctx: &Context) -> anyhow::Result<Vec<String>>;
    fn get_trigger_images(&self, ctx: &Context) -> anyhow::Result<Vec<image::DynamicImage>>;
}

impl DetectionExt for Detection {
    fn get_markdown(&self, ctx: &Context) -> anyhow::Result<Vec<String>> {
        let mut v = Vec::new();
        for (index, img) in &self.images {
            let text = ctx.images[*index].words();
            let mut s = String::new();
            img.write_markdown(&text, &mut s)?;
            v.push(s);
        }

        if let Some(title) = &self.title {
            let words = ctx.title.as_ref().unwrap();
            let mut s = String::new();
            title.write_markdown(&words.as_words(), &mut s)?;
            v.push(s);
        }

        if let Some(body) = &self.body {
            let words = ctx.body.as_ref().unwrap();
            let mut s = String::new();
            body.write_markdown(&words.as_words(), &mut s)?;
            v.push(s);
        }

        Ok(v)
    }

    fn get_trigger_images(&self, ctx: &Context) -> anyhow::Result<Vec<image::DynamicImage>> {
        let mut v = Vec::new();
        for (index, detected) in &self.images {
            let image = &ctx.images[*index];

            if let Some(image) = image.get_trigger_words_image(detected) {
                v.push(image);
            }
        }

        Ok(v)
    }
}

pub trait ModerationExt {
    fn is_removed(&self) -> bool;
    fn has_any_mod_action_by_human(&self) -> bool;
}

impl ModerationExt for Submission {
    fn is_removed(&self) -> bool {
        self.moderation()
            .is_some_and(|moddata| moddata.removed || moddata.banned_by.is_some())
    }

    fn has_any_mod_action_by_human(&self) -> bool {
        let Some(moddata) = self.moderation() else {
            return false;
        };

        for option in [
            moddata.approved_by.as_ref(),
            moddata.removed_by.as_ref(),
            moddata.banned_by.as_ref(),
        ] {
            if let Some(by) = option {
                if by != "AutoModerator" && by != "reddit" {
                    return true;
                }
            }
        }

        false
    }
}

impl<T> ModerationExt for LatestComment<T> {
    fn is_removed(&self) -> bool {
        self.removed().is_some_and(|b| b) || self.banned_by().is_some()
    }

    fn has_any_mod_action_by_human(&self) -> bool {
        for option in [self.approved_by(), self.banned_by()] {
            if let Some(by) = option {
                if by != "AutoModerator" && by != "reddit" {
                    return true;
                }
            }
        }

        false
    }
}

impl ModerationExt for roux::api::ArticleCommentData {
    fn is_removed(&self) -> bool {
        self.common.removed.is_some_and(|b| b) || self.common.banned_by.is_some()
    }

    fn has_any_mod_action_by_human(&self) -> bool {
        for option in [
            self.common.approved_by.as_ref(),
            self.common.banned_by.as_ref(),
        ] {
            if let Some(by) = option {
                if by != "AutoModerator" && by != "reddit" {
                    return true;
                }
            }
        }

        false
    }
}
