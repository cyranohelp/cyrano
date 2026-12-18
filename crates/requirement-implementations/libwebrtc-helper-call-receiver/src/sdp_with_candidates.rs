/// An ICE candidate that the peer connection gathered for one media section
/// of its offer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GatheredCandidate {
    /// The index of the media section (`m=` line) that the candidate is for.
    pub(crate) media_section_index: usize,
    /// The candidate's attribute, `candidate:…`, without `a=`.
    pub(crate) candidate: String,
}

/// The offer's SDP with the first media section's gathered candidates, and the
/// end of candidates marked in every section: the support app receives no
/// candidate apart. libwebrtc's bindings expose only the description it
/// created, before gathering.
///
/// The offer bundles its media sections, which the support app's browser
/// accepts: they all use the first section's transport. libwebrtc still
/// gathers a set of candidates for each section, since its bindings leave its
/// bundle policy balanced, and writing them all would triple the offer.
pub(crate) fn sdp_with_candidates(sdp: &str, candidates: &[GatheredCandidate]) -> String {
    let line_ending = if sdp.contains("\r\n") { "\r\n" } else { "\n" };
    let mut sections: Vec<Vec<&str>> = vec![Vec::new()];
    for line in sdp.lines().filter(|line| !line.is_empty()) {
        if line.starts_with("m=") {
            sections.push(Vec::new());
        }
        sections.last_mut().expect("starts with the session section").push(line);
    }
    let mut merged_sdp = String::with_capacity(sdp.len());
    for (section_number, section_lines) in sections.iter().enumerate() {
        for line in section_lines {
            merged_sdp.push_str(line);
            merged_sdp.push_str(line_ending);
        }
        // The first section describes the session, not a medium.
        let Some(media_section_index) = section_number.checked_sub(1) else {
            continue;
        };
        if media_section_index == 0 {
            for gathered_candidate in
                candidates.iter().filter(|gathered_candidate| gathered_candidate.media_section_index == 0)
            {
                merged_sdp.push_str("a=");
                merged_sdp.push_str(&gathered_candidate.candidate);
                merged_sdp.push_str(line_ending);
            }
        }
        merged_sdp.push_str("a=end-of-candidates");
        merged_sdp.push_str(line_ending);
    }
    merged_sdp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_media_sections_candidates_are_added_to_its_end() {
        // Setup SUT
        let sdp =
            "v=0\r\ns=-\r\nm=audio 9 UDP/TLS/RTP/SAVPF 111\r\na=mid:0\r\nm=video 9 UDP/TLS/RTP/SAVPF 96\r\na=mid:1\r\n";

        // Exercise
        let merged_sdp = sdp_with_candidates(
            sdp,
            &[
                GatheredCandidate {
                    media_section_index: 0,
                    candidate: "candidate:1 1 udp 2122260223 192.168.1.2 50000 typ host".to_owned(),
                },
                GatheredCandidate {
                    media_section_index: 0,
                    candidate: "candidate:2 1 udp 1686052607 203.0.113.7 50000 typ srflx".to_owned(),
                },
            ],
        );

        // Verify
        assert_eq!(
            merged_sdp,
            "v=0\r\ns=-\r\n\
             m=audio 9 UDP/TLS/RTP/SAVPF 111\r\na=mid:0\r\n\
             a=candidate:1 1 udp 2122260223 192.168.1.2 50000 typ host\r\n\
             a=candidate:2 1 udp 1686052607 203.0.113.7 50000 typ srflx\r\na=end-of-candidates\r\n\
             m=video 9 UDP/TLS/RTP/SAVPF 96\r\na=mid:1\r\na=end-of-candidates\r\n"
        );
    }

    #[test]
    fn the_candidates_of_the_other_media_sections_are_left_out() {
        // Setup SUT
        let sdp =
            "v=0\r\ns=-\r\nm=audio 9 UDP/TLS/RTP/SAVPF 111\r\na=mid:0\r\nm=video 9 UDP/TLS/RTP/SAVPF 96\r\na=mid:1\r\n";

        // Exercise
        let merged_sdp = sdp_with_candidates(
            sdp,
            &[GatheredCandidate {
                media_section_index: 1,
                candidate: "candidate:3 1 udp 2122260223 192.168.1.2 50001 typ host".to_owned(),
            }],
        );

        // Verify
        assert_eq!(
            merged_sdp,
            "v=0\r\ns=-\r\n\
             m=audio 9 UDP/TLS/RTP/SAVPF 111\r\na=mid:0\r\na=end-of-candidates\r\n\
             m=video 9 UDP/TLS/RTP/SAVPF 96\r\na=mid:1\r\na=end-of-candidates\r\n"
        );
    }

    #[test]
    fn a_media_section_without_candidates_only_marks_their_end() {
        // Setup SUT
        let sdp = "v=0\r\ns=-\r\nm=application 9 UDP/DTLS/SCTP webrtc-datachannel\r\na=mid:2\r\n";

        // Exercise
        let merged_sdp = sdp_with_candidates(sdp, &[]);

        // Verify
        assert_eq!(
            merged_sdp,
            "v=0\r\ns=-\r\nm=application 9 UDP/DTLS/SCTP webrtc-datachannel\r\na=mid:2\r\na=end-of-candidates\r\n"
        );
    }
}
