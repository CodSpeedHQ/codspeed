use serde_json::json;

use super::UploadMetadata;

impl UploadMetadata {
    pub fn get_hash(&self) -> String {
        let upload_metadata_string = json!(&self).to_string();
        sha256::digest(upload_metadata_string)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use insta::{assert_json_snapshot, assert_snapshot};

    use serde_json::json;

    use crate::executor::{ExecutorName, get_executor_from_mode};
    use crate::instruments::{InstrumentName, Instruments};
    use crate::run_environment::{
        LocalData, RepositoryProvider, RunEnvironment, RunEnvironmentMetadata, RunEvent, RunPart,
        Sender,
    };
    use crate::runner_mode::RunnerMode;
    use crate::system::SystemInfo;
    use crate::upload::{
        LATEST_UPLOAD_METADATA_VERSION, ProfileArchiveMetadata, Runner, UploadMetadata,
    };

    #[test]
    fn test_get_metadata_hash() {
        let upload_metadata = UploadMetadata {
            repository_provider: RepositoryProvider::GitHub,
            version: Some(LATEST_UPLOAD_METADATA_VERSION),
            tokenless: true,
            profile_archive_metadata: ProfileArchiveMetadata {
                encoding: Some("gzip".into()),
                size: 629145600,
                crc64nvme: "SVWSLdzczJc=".into(),
                part_size: 268435456,
                part_crc64nvmes: vec![
                    "w7Dr86r5+2I=".into(),
                    "puujmsfPTns=".into(),
                    "Tt/QAZdhKk4=".into(),
                ],
            },
            runner: Runner {
                name: "codspeed-runner".into(),
                version: "2.1.0".into(),
                instruments: vec![InstrumentName::MongoDB],
                executor: ExecutorName::Valgrind,
                exclude_allocations: false,
                simulation_track_subprocess: false,
                macro_runner_config: json!({
                    "macroAgentVersion": "0.4.0",
                    "hostImageName": "packer-ubuntu24-x86-post-20261120093416",
                    "guestImageName": "packer-ubuntu24-x86-post-20261120093416",
                    "runtimeConfig": { "isolation": "strict" },
                })
                .as_object()
                .cloned(),
                system_info: SystemInfo::test(),
            },
            run_environment: RunEnvironment::GithubActions,
            commit_hash: "5bd77cb0da72bef094893ed45fb793ff16ecfbe3".into(),
            allow_empty: false,
            run_environment_metadata: RunEnvironmentMetadata {
                ref_: "refs/pull/29/merge".into(),
                head_ref: Some("chore/native-action-runner".into()),
                base_ref: Some("main".into()),
                owner: "CodSpeedHQ".into(),
                repository: "codspeed-node".into(),
                event: RunEvent::PullRequest,
                sender: Some(Sender {
                    id: "19605940".into(),
                    login: "adriencaccia".into(),
                }),
                local_data: None,
                repository_root_path: "/home/runner/work/codspeed-node/codspeed-node/".into(),
            },
            run_part: Some(RunPart {
                run_id: "7044765741".into(),
                run_attempt: Some(2),
                run_part_id: "benchmarks_3.2.2".into(),
                job_name: "codspeed".into(),
                metadata: BTreeMap::from([
                    ("someKey".into(), "someValue".into()),
                    ("anotherKey".into(), "anotherValue".into()),
                ]),
            }),
        };

        let hash = upload_metadata.get_hash();
        assert_snapshot!(
            hash,
            // Caution: when changing this value, we need to ensure that
            // the related backend snapshot remains the same
            @"833148bcb8a4f0bcefd525af3b7ffe5c13d1546c5a07ec0462933ad0bafb9c2d"
        );
        assert_json_snapshot!(upload_metadata);
    }

    #[test]
    fn test_telemetry_runs_upload_as_analysis_with_the_telemetry_instrument() {
        let instruments = Instruments {
            mongodb: None,
            telemetry: true,
        };
        let runner = Runner {
            name: "codspeed-runner".into(),
            version: "5.5.0".into(),
            instruments: instruments.get_active_instrument_names(),
            executor: get_executor_from_mode(&RunnerMode::Telemetry, None).name(),
            exclude_allocations: false,
            simulation_track_subprocess: false,
            macro_runner_config: None,
            system_info: SystemInfo::test(),
        };

        let runner = serde_json::to_value(&runner).unwrap();
        assert_eq!(runner["executor"], "analysis");
        assert_eq!(runner["instruments"], json!(["Telemetry"]));
    }

    #[test]
    fn test_get_local_metadata_hash() {
        let upload_metadata = UploadMetadata {
            repository_provider: RepositoryProvider::Project,
            version: Some(LATEST_UPLOAD_METADATA_VERSION),
            tokenless: false,
            profile_archive_metadata: ProfileArchiveMetadata {
                encoding: Some("gzip".into()),
                size: 20480,
                crc64nvme: "XMXoclwBfLo=".into(),
                part_size: 16777216,
                part_crc64nvmes: vec!["XMXoclwBfLo=".into()],
            },
            runner: Runner {
                name: "codspeed-runner".into(),
                version: "4.11.1".into(),
                instruments: vec![],
                executor: ExecutorName::Valgrind,
                exclude_allocations: false,
                simulation_track_subprocess: false,
                macro_runner_config: None,
                system_info: SystemInfo {
                    os: crate::system::SupportedOs::Linux(
                        crate::system::LinuxDistribution::Other {
                            name: "nixos".into(),
                            version: Some("25.11".into()),
                        },
                    ),
                    arch: "x86_64".to_string(),
                    host: "badlands".to_string(),
                    user: "guillaume".to_string(),
                    cpu_brand: "11th Gen Intel(R) Core(TM) i5-11400H @ 2.70GHz".to_string(),
                    cpu_name: "cpu0".to_string(),
                    cpu_vendor_id: "GenuineIntel".to_string(),
                    cpu_cores: 6,
                    total_memory_gb: 16,
                    cpu_flags: vec![
                        "sse2".to_string(),
                        "avx".to_string(),
                        "avx2".to_string(),
                        "erms".to_string(),
                    ],
                },
            },
            run_environment: RunEnvironment::Local,
            commit_hash: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
            allow_empty: false,
            run_environment_metadata: RunEnvironmentMetadata {
                ref_: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
                head_ref: None,
                base_ref: None,
                owner: "GuillaumeLagrange".into(),
                repository: "local-runs".into(),
                event: RunEvent::Local,
                sender: None,
                local_data: Some(LocalData {
                    expected_run_parts_count: 1,
                }),
                repository_root_path: "/home/guillaume/codspeed/runner/".into(),
            },
            run_part: Some(RunPart {
                run_id: "e0878123-c467-4191-994b-8560d8a7424e".into(),
                run_attempt: None,
                run_part_id: "valgrind".into(),
                job_name: "local-job".into(),
                metadata: BTreeMap::new(),
            }),
        };

        let hash = upload_metadata.get_hash();
        assert_snapshot!(
            hash,
            // Caution: when changing this value, we need to ensure that
            // the related backend snapshot remains the same
            @"00db35a31f89fb1c40342482dd428d657d5816ac3c7eb691b2ea64f17bafee26"
        );
        assert_json_snapshot!(upload_metadata);
    }
}
