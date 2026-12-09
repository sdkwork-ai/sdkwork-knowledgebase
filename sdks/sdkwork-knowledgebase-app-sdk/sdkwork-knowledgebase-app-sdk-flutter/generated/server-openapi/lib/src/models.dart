Map<String, dynamic>? _sdkworkAsMap(dynamic value) {
  if (value is Map<String, dynamic>) {
    return value;
  }
  if (value is Map) {
    return value.map((key, item) => MapEntry(key.toString(), item));
  }
  return null;
}

List<dynamic>? _sdkworkAsList(dynamic value) {
  return value is List ? value : null;
}

class CreateKnowledgeSpaceRequest {
  final String name;
  final String? description;
  final String? knowledgeMode;

  CreateKnowledgeSpaceRequest({
    required this.name,
    this.description,
    this.knowledgeMode
  });

  factory CreateKnowledgeSpaceRequest.fromJson(Map<String, dynamic> json) {
    return CreateKnowledgeSpaceRequest(
      name: (() {
        final value = json['name']?.toString();
        if (value == null) {
          throw FormatException('CreateKnowledgeSpaceRequest.name is required');
        }
        return value;
      })(),
      description: json['description']?.toString(),
      knowledgeMode: json['knowledgeMode']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'name': name,
      'description': description,
      'knowledgeMode': knowledgeMode,
    };
  }
}

class UpdateKnowledgeSpaceRequest {
  final String? name;
  final String? description;

  UpdateKnowledgeSpaceRequest({
    this.name,
    this.description
  });

  factory UpdateKnowledgeSpaceRequest.fromJson(Map<String, dynamic> json) {
    return UpdateKnowledgeSpaceRequest(
      name: json['name']?.toString(),
      description: json['description']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'name': name,
      'description': description,
    };
  }
}

class KnowledgeSpace {
  final String id;
  final String uuid;
  final String name;
  final String? description;
  final String? driveSpaceId;
  final String status;
  final bool okfBundleInitialized;
  final String? knowledgeMode;

  KnowledgeSpace({
    required this.id,
    required this.uuid,
    required this.name,
    this.description,
    this.driveSpaceId,
    required this.status,
    required this.okfBundleInitialized,
    this.knowledgeMode
  });

  factory KnowledgeSpace.fromJson(Map<String, dynamic> json) {
    return KnowledgeSpace(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeSpace.id is required');
        }
        return value;
      })(),
      uuid: (() {
        final value = json['uuid']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeSpace.uuid is required');
        }
        return value;
      })(),
      name: (() {
        final value = json['name']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeSpace.name is required');
        }
        return value;
      })(),
      description: json['description']?.toString(),
      driveSpaceId: json['driveSpaceId']?.toString(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeSpace.status is required');
        }
        return value;
      })(),
      okfBundleInitialized: (() {
        final value = json['okfBundleInitialized'];
        if (value is! bool) {
          throw FormatException('KnowledgeSpace.okfBundleInitialized is required');
        }
        return value;
      })(),
      knowledgeMode: json['knowledgeMode']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'uuid': uuid,
      'name': name,
      'description': description,
      'driveSpaceId': driveSpaceId,
      'status': status,
      'okfBundleInitialized': okfBundleInitialized,
      'knowledgeMode': knowledgeMode,
    };
  }
}

class KnowledgeIngestRequest {
  final String spaceId;
  final String title;
  final String? payloadMarkdown;
  final String? sourceUrl;
  final String idempotencyKey;

  KnowledgeIngestRequest({
    required this.spaceId,
    required this.title,
    this.payloadMarkdown,
    this.sourceUrl,
    required this.idempotencyKey
  });

  factory KnowledgeIngestRequest.fromJson(Map<String, dynamic> json) {
    return KnowledgeIngestRequest(
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeIngestRequest.spaceId is required');
        }
        return value;
      })(),
      title: (() {
        final value = json['title']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeIngestRequest.title is required');
        }
        return value;
      })(),
      payloadMarkdown: json['payloadMarkdown']?.toString(),
      sourceUrl: json['sourceUrl']?.toString(),
      idempotencyKey: (() {
        final value = json['idempotencyKey']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeIngestRequest.idempotencyKey is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'spaceId': spaceId,
      'title': title,
      'payloadMarkdown': payloadMarkdown,
      'sourceUrl': sourceUrl,
      'idempotencyKey': idempotencyKey,
    };
  }
}

class IngestionJob {
  final String id;
  final String spaceId;
  final String sourceType;
  final String idempotencyKey;
  final String state;
  final String? errorMessage;

  IngestionJob({
    required this.id,
    required this.spaceId,
    required this.sourceType,
    required this.idempotencyKey,
    required this.state,
    this.errorMessage
  });

  factory IngestionJob.fromJson(Map<String, dynamic> json) {
    return IngestionJob(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('IngestionJob.id is required');
        }
        return value;
      })(),
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('IngestionJob.spaceId is required');
        }
        return value;
      })(),
      sourceType: (() {
        final value = json['sourceType']?.toString();
        if (value == null) {
          throw FormatException('IngestionJob.sourceType is required');
        }
        return value;
      })(),
      idempotencyKey: (() {
        final value = json['idempotencyKey']?.toString();
        if (value == null) {
          throw FormatException('IngestionJob.idempotencyKey is required');
        }
        return value;
      })(),
      state: (() {
        final value = json['state']?.toString();
        if (value == null) {
          throw FormatException('IngestionJob.state is required');
        }
        return value;
      })(),
      errorMessage: json['errorMessage']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'spaceId': spaceId,
      'sourceType': sourceType,
      'idempotencyKey': idempotencyKey,
      'state': state,
      'errorMessage': errorMessage,
    };
  }
}

class KnowledgeDriveImportRequest {
  final String spaceId;
  final String title;
  final String driveSpaceId;
  final String driveNodeId;
  final String idempotencyKey;
  final String? language;

  KnowledgeDriveImportRequest({
    required this.spaceId,
    required this.title,
    required this.driveSpaceId,
    required this.driveNodeId,
    required this.idempotencyKey,
    this.language
  });

  factory KnowledgeDriveImportRequest.fromJson(Map<String, dynamic> json) {
    return KnowledgeDriveImportRequest(
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDriveImportRequest.spaceId is required');
        }
        return value;
      })(),
      title: (() {
        final value = json['title']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDriveImportRequest.title is required');
        }
        return value;
      })(),
      driveSpaceId: (() {
        final value = json['driveSpaceId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDriveImportRequest.driveSpaceId is required');
        }
        return value;
      })(),
      driveNodeId: (() {
        final value = json['driveNodeId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDriveImportRequest.driveNodeId is required');
        }
        return value;
      })(),
      idempotencyKey: (() {
        final value = json['idempotencyKey']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDriveImportRequest.idempotencyKey is required');
        }
        return value;
      })(),
      language: json['language']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'spaceId': spaceId,
      'title': title,
      'driveSpaceId': driveSpaceId,
      'driveNodeId': driveNodeId,
      'idempotencyKey': idempotencyKey,
      'language': language,
    };
  }
}

class KnowledgeGitImportRequest {
  final String spaceId;
  final String repoUrl;
  final String? branch;
  final String idempotencyKey;
  final String? gitAccessToken;

  KnowledgeGitImportRequest({
    required this.spaceId,
    required this.repoUrl,
    this.branch,
    required this.idempotencyKey,
    this.gitAccessToken
  });

  factory KnowledgeGitImportRequest.fromJson(Map<String, dynamic> json) {
    return KnowledgeGitImportRequest(
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeGitImportRequest.spaceId is required');
        }
        return value;
      })(),
      repoUrl: (() {
        final value = json['repoUrl']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeGitImportRequest.repoUrl is required');
        }
        return value;
      })(),
      branch: json['branch']?.toString(),
      idempotencyKey: (() {
        final value = json['idempotencyKey']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeGitImportRequest.idempotencyKey is required');
        }
        return value;
      })(),
      gitAccessToken: json['gitAccessToken']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'spaceId': spaceId,
      'repoUrl': repoUrl,
      'branch': branch,
      'idempotencyKey': idempotencyKey,
      'gitAccessToken': gitAccessToken,
    };
  }
}

class KnowledgeGitImportResult {
  final int importedCount;
  final int skippedCount;

  KnowledgeGitImportResult({
    required this.importedCount,
    required this.skippedCount
  });

  factory KnowledgeGitImportResult.fromJson(Map<String, dynamic> json) {
    return KnowledgeGitImportResult(
      importedCount: (() {
        final value = json['importedCount'];
        if (value is! int) {
          throw FormatException('KnowledgeGitImportResult.importedCount is required');
        }
        return value;
      })(),
      skippedCount: (() {
        final value = json['skippedCount'];
        if (value is! int) {
          throw FormatException('KnowledgeGitImportResult.skippedCount is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'importedCount': importedCount,
      'skippedCount': skippedCount,
    };
  }
}

class KnowledgeSource {
  final String id;
  final String spaceId;
  final String sourceType;
  final String? provider;
  final String? driveBucket;
  final String? drivePrefix;

  KnowledgeSource({
    required this.id,
    required this.spaceId,
    required this.sourceType,
    this.provider,
    this.driveBucket,
    this.drivePrefix
  });

  factory KnowledgeSource.fromJson(Map<String, dynamic> json) {
    return KnowledgeSource(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeSource.id is required');
        }
        return value;
      })(),
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeSource.spaceId is required');
        }
        return value;
      })(),
      sourceType: (() {
        final value = json['sourceType']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeSource.sourceType is required');
        }
        return value;
      })(),
      provider: json['provider']?.toString(),
      driveBucket: json['driveBucket']?.toString(),
      drivePrefix: json['drivePrefix']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'spaceId': spaceId,
      'sourceType': sourceType,
      'provider': provider,
      'driveBucket': driveBucket,
      'drivePrefix': drivePrefix,
    };
  }
}

class KnowledgeDocument {
  final String id;
  final String spaceId;
  final String? sourceId;
  final String? originalFileDriveNodeId;
  final String title;
  final String? mimeType;
  final String? language;
  final String? currentVersionId;
  final String visibility;
  final String contentState;
  final String indexState;

  KnowledgeDocument({
    required this.id,
    required this.spaceId,
    this.sourceId,
    this.originalFileDriveNodeId,
    required this.title,
    this.mimeType,
    this.language,
    this.currentVersionId,
    required this.visibility,
    required this.contentState,
    required this.indexState
  });

  factory KnowledgeDocument.fromJson(Map<String, dynamic> json) {
    return KnowledgeDocument(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDocument.id is required');
        }
        return value;
      })(),
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDocument.spaceId is required');
        }
        return value;
      })(),
      sourceId: json['sourceId']?.toString(),
      originalFileDriveNodeId: json['originalFileDriveNodeId']?.toString(),
      title: (() {
        final value = json['title']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDocument.title is required');
        }
        return value;
      })(),
      mimeType: json['mimeType']?.toString(),
      language: json['language']?.toString(),
      currentVersionId: json['currentVersionId']?.toString(),
      visibility: (() {
        final value = json['visibility']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDocument.visibility is required');
        }
        return value;
      })(),
      contentState: (() {
        final value = json['contentState']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDocument.contentState is required');
        }
        return value;
      })(),
      indexState: (() {
        final value = json['indexState']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDocument.indexState is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'spaceId': spaceId,
      'sourceId': sourceId,
      'originalFileDriveNodeId': originalFileDriveNodeId,
      'title': title,
      'mimeType': mimeType,
      'language': language,
      'currentVersionId': currentVersionId,
      'visibility': visibility,
      'contentState': contentState,
      'indexState': indexState,
    };
  }
}

class KnowledgeDocumentContent {
  final String documentId;
  final String contentMarkdown;
  final String contentSource;
  final String contentVersion;

  KnowledgeDocumentContent({
    required this.documentId,
    required this.contentMarkdown,
    required this.contentSource,
    required this.contentVersion
  });

  factory KnowledgeDocumentContent.fromJson(Map<String, dynamic> json) {
    return KnowledgeDocumentContent(
      documentId: (() {
        final value = json['documentId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDocumentContent.documentId is required');
        }
        return value;
      })(),
      contentMarkdown: (() {
        final value = json['contentMarkdown']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDocumentContent.contentMarkdown is required');
        }
        return value;
      })(),
      contentSource: (() {
        final value = json['contentSource']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDocumentContent.contentSource is required');
        }
        return value;
      })(),
      contentVersion: (() {
        final value = json['contentVersion']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDocumentContent.contentVersion is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'documentId': documentId,
      'contentMarkdown': contentMarkdown,
      'contentSource': contentSource,
      'contentVersion': contentVersion,
    };
  }
}

class KnowledgeDocumentVersion {
  final String id;
  final String documentId;
  final String versionNo;
  final String originalObjectRefId;
  final String? checksumSha256Hex;
  final String sizeBytes;
  final String? mimeType;
  final String parseState;
  final String indexState;

  KnowledgeDocumentVersion({
    required this.id,
    required this.documentId,
    required this.versionNo,
    required this.originalObjectRefId,
    this.checksumSha256Hex,
    required this.sizeBytes,
    this.mimeType,
    required this.parseState,
    required this.indexState
  });

  factory KnowledgeDocumentVersion.fromJson(Map<String, dynamic> json) {
    return KnowledgeDocumentVersion(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDocumentVersion.id is required');
        }
        return value;
      })(),
      documentId: (() {
        final value = json['documentId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDocumentVersion.documentId is required');
        }
        return value;
      })(),
      versionNo: (() {
        final value = json['versionNo']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDocumentVersion.versionNo is required');
        }
        return value;
      })(),
      originalObjectRefId: (() {
        final value = json['originalObjectRefId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDocumentVersion.originalObjectRefId is required');
        }
        return value;
      })(),
      checksumSha256Hex: json['checksumSha256Hex']?.toString(),
      sizeBytes: (() {
        final value = json['sizeBytes']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDocumentVersion.sizeBytes is required');
        }
        return value;
      })(),
      mimeType: json['mimeType']?.toString(),
      parseState: (() {
        final value = json['parseState']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDocumentVersion.parseState is required');
        }
        return value;
      })(),
      indexState: (() {
        final value = json['indexState']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDocumentVersion.indexState is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'documentId': documentId,
      'versionNo': versionNo,
      'originalObjectRefId': originalObjectRefId,
      'checksumSha256Hex': checksumSha256Hex,
      'sizeBytes': sizeBytes,
      'mimeType': mimeType,
      'parseState': parseState,
      'indexState': indexState,
    };
  }
}

class KnowledgeOkfBundleFile {
  final String id;
  final String spaceId;
  final String logicalPath;
  final String bundleRelativePath;
  final String entryType;
  final String artifactRole;
  final String driveBucket;
  final String driveObjectKey;
  final String? checksumSha256Hex;
  final String? stagedImportRoot;
  final String? importId;

  KnowledgeOkfBundleFile({
    required this.id,
    required this.spaceId,
    required this.logicalPath,
    required this.bundleRelativePath,
    required this.entryType,
    required this.artifactRole,
    required this.driveBucket,
    required this.driveObjectKey,
    this.checksumSha256Hex,
    this.stagedImportRoot,
    this.importId
  });

  factory KnowledgeOkfBundleFile.fromJson(Map<String, dynamic> json) {
    return KnowledgeOkfBundleFile(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeOkfBundleFile.id is required');
        }
        return value;
      })(),
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeOkfBundleFile.spaceId is required');
        }
        return value;
      })(),
      logicalPath: (() {
        final value = json['logicalPath']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeOkfBundleFile.logicalPath is required');
        }
        return value;
      })(),
      bundleRelativePath: (() {
        final value = json['bundleRelativePath']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeOkfBundleFile.bundleRelativePath is required');
        }
        return value;
      })(),
      entryType: (() {
        final value = json['entryType']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeOkfBundleFile.entryType is required');
        }
        return value;
      })(),
      artifactRole: (() {
        final value = json['artifactRole']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeOkfBundleFile.artifactRole is required');
        }
        return value;
      })(),
      driveBucket: (() {
        final value = json['driveBucket']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeOkfBundleFile.driveBucket is required');
        }
        return value;
      })(),
      driveObjectKey: (() {
        final value = json['driveObjectKey']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeOkfBundleFile.driveObjectKey is required');
        }
        return value;
      })(),
      checksumSha256Hex: json['checksumSha256Hex']?.toString(),
      stagedImportRoot: json['stagedImportRoot']?.toString(),
      importId: json['importId']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'spaceId': spaceId,
      'logicalPath': logicalPath,
      'bundleRelativePath': bundleRelativePath,
      'entryType': entryType,
      'artifactRole': artifactRole,
      'driveBucket': driveBucket,
      'driveObjectKey': driveObjectKey,
      'checksumSha256Hex': checksumSha256Hex,
      'stagedImportRoot': stagedImportRoot,
      'importId': importId,
    };
  }
}

class KnowledgeDriveImportResult {
  final KnowledgeSource source;
  final KnowledgeDocument document;
  final KnowledgeDocumentVersion version;
  final KnowledgeDriveObjectRef originalObjectRef;
  final IngestionJob job;

  KnowledgeDriveImportResult({
    required this.source,
    required this.document,
    required this.version,
    required this.originalObjectRef,
    required this.job
  });

  factory KnowledgeDriveImportResult.fromJson(Map<String, dynamic> json) {
    return KnowledgeDriveImportResult(
      source: (() {
        final map = _sdkworkAsMap(json['source']);
        if (map == null) {
          throw FormatException('KnowledgeDriveImportResult.source is required');
        }
        return KnowledgeSource.fromJson(map);
      })(),
      document: (() {
        final map = _sdkworkAsMap(json['document']);
        if (map == null) {
          throw FormatException('KnowledgeDriveImportResult.document is required');
        }
        return KnowledgeDocument.fromJson(map);
      })(),
      version: (() {
        final map = _sdkworkAsMap(json['version']);
        if (map == null) {
          throw FormatException('KnowledgeDriveImportResult.version is required');
        }
        return KnowledgeDocumentVersion.fromJson(map);
      })(),
      originalObjectRef: (() {
        final map = _sdkworkAsMap(json['originalObjectRef']);
        if (map == null) {
          throw FormatException('KnowledgeDriveImportResult.originalObjectRef is required');
        }
        return KnowledgeDriveObjectRef.fromJson(map);
      })(),
      job: (() {
        final map = _sdkworkAsMap(json['job']);
        if (map == null) {
          throw FormatException('KnowledgeDriveImportResult.job is required');
        }
        return IngestionJob.fromJson(map);
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'source': source.toJson(),
      'document': document.toJson(),
      'version': version.toJson(),
      'originalObjectRef': originalObjectRef.toJson(),
      'job': job.toJson(),
    };
  }
}

class KnowledgeDriveObjectRef {
  final String id;
  final String spaceId;
  final String? driveSpaceId;
  final String? driveNodeId;
  final String? logicalPath;
  final String? contentType;
  final String sizeBytes;
  final String? checksumSha256Hex;
  final String objectRole;
  final String accessMode;

  KnowledgeDriveObjectRef({
    required this.id,
    required this.spaceId,
    required this.driveSpaceId,
    required this.driveNodeId,
    this.logicalPath,
    this.contentType,
    required this.sizeBytes,
    this.checksumSha256Hex,
    required this.objectRole,
    required this.accessMode
  });

  factory KnowledgeDriveObjectRef.fromJson(Map<String, dynamic> json) {
    return KnowledgeDriveObjectRef(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDriveObjectRef.id is required');
        }
        return value;
      })(),
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDriveObjectRef.spaceId is required');
        }
        return value;
      })(),
      driveSpaceId: (() {
        if (!json.containsKey('driveSpaceId')) {
          throw FormatException('KnowledgeDriveObjectRef.driveSpaceId is required');
        }
        final _sdkworkRequiredValue = json['driveSpaceId'];
        if (_sdkworkRequiredValue == null) {
          return null;
        }
        return (() {
        final value = _sdkworkRequiredValue?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDriveObjectRef.driveSpaceId is required');
        }
        return value;
      })();
      })(),
      driveNodeId: (() {
        if (!json.containsKey('driveNodeId')) {
          throw FormatException('KnowledgeDriveObjectRef.driveNodeId is required');
        }
        final _sdkworkRequiredValue = json['driveNodeId'];
        if (_sdkworkRequiredValue == null) {
          return null;
        }
        return (() {
        final value = _sdkworkRequiredValue?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDriveObjectRef.driveNodeId is required');
        }
        return value;
      })();
      })(),
      logicalPath: json['logicalPath']?.toString(),
      contentType: json['contentType']?.toString(),
      sizeBytes: (() {
        final value = json['sizeBytes']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDriveObjectRef.sizeBytes is required');
        }
        return value;
      })(),
      checksumSha256Hex: json['checksumSha256Hex']?.toString(),
      objectRole: (() {
        final value = json['objectRole']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDriveObjectRef.objectRole is required');
        }
        return value;
      })(),
      accessMode: (() {
        final value = json['accessMode']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeDriveObjectRef.accessMode is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'spaceId': spaceId,
      'driveSpaceId': driveSpaceId,
      'driveNodeId': driveNodeId,
      'logicalPath': logicalPath,
      'contentType': contentType,
      'sizeBytes': sizeBytes,
      'checksumSha256Hex': checksumSha256Hex,
      'objectRole': objectRole,
      'accessMode': accessMode,
    };
  }
}

class CreateKnowledgeDocumentRequest {
  final String spaceId;
  final String? sourceId;
  final String title;
  final String? mimeType;
  final String? language;
  final String? visibility;

  CreateKnowledgeDocumentRequest({
    required this.spaceId,
    this.sourceId,
    required this.title,
    this.mimeType,
    this.language,
    this.visibility
  });

  factory CreateKnowledgeDocumentRequest.fromJson(Map<String, dynamic> json) {
    return CreateKnowledgeDocumentRequest(
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('CreateKnowledgeDocumentRequest.spaceId is required');
        }
        return value;
      })(),
      sourceId: json['sourceId']?.toString(),
      title: (() {
        final value = json['title']?.toString();
        if (value == null) {
          throw FormatException('CreateKnowledgeDocumentRequest.title is required');
        }
        return value;
      })(),
      mimeType: json['mimeType']?.toString(),
      language: json['language']?.toString(),
      visibility: json['visibility']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'spaceId': spaceId,
      'sourceId': sourceId,
      'title': title,
      'mimeType': mimeType,
      'language': language,
      'visibility': visibility,
    };
  }
}

class CreateKnowledgeDocumentVersionRequest {
  final String documentId;
  final String originalObjectRefId;
  final String? checksumSha256Hex;
  final String sizeBytes;
  final String? mimeType;

  CreateKnowledgeDocumentVersionRequest({
    required this.documentId,
    required this.originalObjectRefId,
    this.checksumSha256Hex,
    required this.sizeBytes,
    this.mimeType
  });

  factory CreateKnowledgeDocumentVersionRequest.fromJson(Map<String, dynamic> json) {
    return CreateKnowledgeDocumentVersionRequest(
      documentId: (() {
        final value = json['documentId']?.toString();
        if (value == null) {
          throw FormatException('CreateKnowledgeDocumentVersionRequest.documentId is required');
        }
        return value;
      })(),
      originalObjectRefId: (() {
        final value = json['originalObjectRefId']?.toString();
        if (value == null) {
          throw FormatException('CreateKnowledgeDocumentVersionRequest.originalObjectRefId is required');
        }
        return value;
      })(),
      checksumSha256Hex: json['checksumSha256Hex']?.toString(),
      sizeBytes: (() {
        final value = json['sizeBytes']?.toString();
        if (value == null) {
          throw FormatException('CreateKnowledgeDocumentVersionRequest.sizeBytes is required');
        }
        return value;
      })(),
      mimeType: json['mimeType']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'documentId': documentId,
      'originalObjectRefId': originalObjectRefId,
      'checksumSha256Hex': checksumSha256Hex,
      'sizeBytes': sizeBytes,
      'mimeType': mimeType,
    };
  }
}

class OkfIndexDocument {
  final String markdown;

  OkfIndexDocument({
    required this.markdown
  });

  factory OkfIndexDocument.fromJson(Map<String, dynamic> json) {
    return OkfIndexDocument(
      markdown: (() {
        final value = json['markdown']?.toString();
        if (value == null) {
          throw FormatException('OkfIndexDocument.markdown is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'markdown': markdown,
    };
  }
}

class OkfLogDocument {
  final String markdown;

  OkfLogDocument({
    required this.markdown
  });

  factory OkfLogDocument.fromJson(Map<String, dynamic> json) {
    return OkfLogDocument(
      markdown: (() {
        final value = json['markdown']?.toString();
        if (value == null) {
          throw FormatException('OkfLogDocument.markdown is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'markdown': markdown,
    };
  }
}

class OkfProfileDocument {
  final String agentsMarkdown;
  final String schemaYaml;

  OkfProfileDocument({
    required this.agentsMarkdown,
    required this.schemaYaml
  });

  factory OkfProfileDocument.fromJson(Map<String, dynamic> json) {
    return OkfProfileDocument(
      agentsMarkdown: (() {
        final value = json['agentsMarkdown']?.toString();
        if (value == null) {
          throw FormatException('OkfProfileDocument.agentsMarkdown is required');
        }
        return value;
      })(),
      schemaYaml: (() {
        final value = json['schemaYaml']?.toString();
        if (value == null) {
          throw FormatException('OkfProfileDocument.schemaYaml is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'agentsMarkdown': agentsMarkdown,
      'schemaYaml': schemaYaml,
    };
  }
}

class OkfConceptSummary {
  final String title;
  final String conceptId;
  final String conceptType;
  final String logicalPath;
  final String description;
  final int sourceCount;
  final String updatedAt;
  final List<String> tags;

  OkfConceptSummary({
    required this.title,
    required this.conceptId,
    required this.conceptType,
    required this.logicalPath,
    required this.description,
    required this.sourceCount,
    required this.updatedAt,
    required this.tags
  });

  factory OkfConceptSummary.fromJson(Map<String, dynamic> json) {
    return OkfConceptSummary(
      title: (() {
        final value = json['title']?.toString();
        if (value == null) {
          throw FormatException('OkfConceptSummary.title is required');
        }
        return value;
      })(),
      conceptId: (() {
        final value = json['conceptId']?.toString();
        if (value == null) {
          throw FormatException('OkfConceptSummary.conceptId is required');
        }
        return value;
      })(),
      conceptType: (() {
        final value = json['conceptType']?.toString();
        if (value == null) {
          throw FormatException('OkfConceptSummary.conceptType is required');
        }
        return value;
      })(),
      logicalPath: (() {
        final value = json['logicalPath']?.toString();
        if (value == null) {
          throw FormatException('OkfConceptSummary.logicalPath is required');
        }
        return value;
      })(),
      description: (() {
        final value = json['description']?.toString();
        if (value == null) {
          throw FormatException('OkfConceptSummary.description is required');
        }
        return value;
      })(),
      sourceCount: (() {
        final value = json['sourceCount'];
        if (value is! int) {
          throw FormatException('OkfConceptSummary.sourceCount is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('OkfConceptSummary.updatedAt is required');
        }
        return value;
      })(),
      tags: (() {
        final list = _sdkworkAsList(json['tags']);
        if (list == null) {
          throw FormatException('OkfConceptSummary.tags is required');
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'title': title,
      'conceptId': conceptId,
      'conceptType': conceptType,
      'logicalPath': logicalPath,
      'description': description,
      'sourceCount': sourceCount,
      'updatedAt': updatedAt,
      'tags': tags.map((item) => item).toList(),
    };
  }
}

class OkfConceptSummaryList {
  final List<OkfConceptSummary> items;
  final PageInfo pageInfo;

  OkfConceptSummaryList({
    required this.items,
    required this.pageInfo
  });

  factory OkfConceptSummaryList.fromJson(Map<String, dynamic> json) {
    return OkfConceptSummaryList(
      items: (() {
        final list = _sdkworkAsList(json['items']);
        if (list == null) {
          throw FormatException('OkfConceptSummaryList.items is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : OkfConceptSummary.fromJson(map);
      })())
            .whereType<OkfConceptSummary>()
            .toList();
      })(),
      pageInfo: (() {
        final map = _sdkworkAsMap(json['pageInfo']);
        if (map == null) {
          throw FormatException('OkfConceptSummaryList.pageInfo is required');
        }
        return PageInfo.fromJson(map);
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'items': items.map((item) => item.toJson()).toList(),
      'pageInfo': pageInfo.toJson(),
    };
  }
}

class KnowledgeOkfConceptRevision {
  final String id;
  final String conceptRowId;
  final String revisionNo;
  final String markdownObjectRefId;
  final String contentHash;
  final String reviewState;
  final String createdAt;

  KnowledgeOkfConceptRevision({
    required this.id,
    required this.conceptRowId,
    required this.revisionNo,
    required this.markdownObjectRefId,
    required this.contentHash,
    required this.reviewState,
    required this.createdAt
  });

  factory KnowledgeOkfConceptRevision.fromJson(Map<String, dynamic> json) {
    return KnowledgeOkfConceptRevision(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeOkfConceptRevision.id is required');
        }
        return value;
      })(),
      conceptRowId: (() {
        final value = json['conceptRowId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeOkfConceptRevision.conceptRowId is required');
        }
        return value;
      })(),
      revisionNo: (() {
        final value = json['revisionNo']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeOkfConceptRevision.revisionNo is required');
        }
        return value;
      })(),
      markdownObjectRefId: (() {
        final value = json['markdownObjectRefId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeOkfConceptRevision.markdownObjectRefId is required');
        }
        return value;
      })(),
      contentHash: (() {
        final value = json['contentHash']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeOkfConceptRevision.contentHash is required');
        }
        return value;
      })(),
      reviewState: (() {
        final value = json['reviewState']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeOkfConceptRevision.reviewState is required');
        }
        return value;
      })(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeOkfConceptRevision.createdAt is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'conceptRowId': conceptRowId,
      'revisionNo': revisionNo,
      'markdownObjectRefId': markdownObjectRefId,
      'contentHash': contentHash,
      'reviewState': reviewState,
      'createdAt': createdAt,
    };
  }
}

class KnowledgeOkfConceptRevisionList {
  final List<KnowledgeOkfConceptRevision> items;
  final PageInfo pageInfo;

  KnowledgeOkfConceptRevisionList({
    required this.items,
    required this.pageInfo
  });

  factory KnowledgeOkfConceptRevisionList.fromJson(Map<String, dynamic> json) {
    return KnowledgeOkfConceptRevisionList(
      items: (() {
        final list = _sdkworkAsList(json['items']);
        if (list == null) {
          throw FormatException('KnowledgeOkfConceptRevisionList.items is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeOkfConceptRevision.fromJson(map);
      })())
            .whereType<KnowledgeOkfConceptRevision>()
            .toList();
      })(),
      pageInfo: (() {
        final map = _sdkworkAsMap(json['pageInfo']);
        if (map == null) {
          throw FormatException('KnowledgeOkfConceptRevisionList.pageInfo is required');
        }
        return PageInfo.fromJson(map);
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'items': items.map((item) => item.toJson()).toList(),
      'pageInfo': pageInfo.toJson(),
    };
  }
}

class OkfQueryRequest {
  final String spaceId;
  final String query;

  OkfQueryRequest({
    required this.spaceId,
    required this.query
  });

  factory OkfQueryRequest.fromJson(Map<String, dynamic> json) {
    return OkfQueryRequest(
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('OkfQueryRequest.spaceId is required');
        }
        return value;
      })(),
      query: (() {
        final value = json['query']?.toString();
        if (value == null) {
          throw FormatException('OkfQueryRequest.query is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'spaceId': spaceId,
      'query': query,
    };
  }
}

class OkfQueryResult {
  final String answerMarkdown;
  final String? traceId;

  OkfQueryResult({
    required this.answerMarkdown,
    this.traceId
  });

  factory OkfQueryResult.fromJson(Map<String, dynamic> json) {
    return OkfQueryResult(
      answerMarkdown: (() {
        final value = json['answerMarkdown']?.toString();
        if (value == null) {
          throw FormatException('OkfQueryResult.answerMarkdown is required');
        }
        return value;
      })(),
      traceId: json['traceId']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'answerMarkdown': answerMarkdown,
      'traceId': traceId,
    };
  }
}

class OkfFileAnswerRequest {
  final String spaceId;
  final String title;
  final String answerMarkdown;

  OkfFileAnswerRequest({
    required this.spaceId,
    required this.title,
    required this.answerMarkdown
  });

  factory OkfFileAnswerRequest.fromJson(Map<String, dynamic> json) {
    return OkfFileAnswerRequest(
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('OkfFileAnswerRequest.spaceId is required');
        }
        return value;
      })(),
      title: (() {
        final value = json['title']?.toString();
        if (value == null) {
          throw FormatException('OkfFileAnswerRequest.title is required');
        }
        return value;
      })(),
      answerMarkdown: (() {
        final value = json['answerMarkdown']?.toString();
        if (value == null) {
          throw FormatException('OkfFileAnswerRequest.answerMarkdown is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'spaceId': spaceId,
      'title': title,
      'answerMarkdown': answerMarkdown,
    };
  }
}

class OkfBundleExportRequest {
  final String spaceId;
  final String exportType;
  final bool? stageForImport;
  final String? importId;

  OkfBundleExportRequest({
    required this.spaceId,
    required this.exportType,
    this.stageForImport,
    this.importId
  });

  factory OkfBundleExportRequest.fromJson(Map<String, dynamic> json) {
    return OkfBundleExportRequest(
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('OkfBundleExportRequest.spaceId is required');
        }
        return value;
      })(),
      exportType: (() {
        final value = json['exportType']?.toString();
        if (value == null) {
          throw FormatException('OkfBundleExportRequest.exportType is required');
        }
        return value;
      })(),
      stageForImport: json['stageForImport'] is bool ? json['stageForImport'] : null,
      importId: json['importId']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'spaceId': spaceId,
      'exportType': exportType,
      'stageForImport': stageForImport,
      'importId': importId,
    };
  }
}

class OkfContextPackRequest {
  final String spaceId;
  final String? query;

  OkfContextPackRequest({
    required this.spaceId,
    this.query
  });

  factory OkfContextPackRequest.fromJson(Map<String, dynamic> json) {
    return OkfContextPackRequest(
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('OkfContextPackRequest.spaceId is required');
        }
        return value;
      })(),
      query: json['query']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'spaceId': spaceId,
      'query': query,
    };
  }
}

class OkfQualityRun {
  final String id;
  final String state;

  OkfQualityRun({
    required this.id,
    required this.state
  });

  factory OkfQualityRun.fromJson(Map<String, dynamic> json) {
    return OkfQualityRun(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('OkfQualityRun.id is required');
        }
        return value;
      })(),
      state: (() {
        final value = json['state']?.toString();
        if (value == null) {
          throw FormatException('OkfQualityRun.state is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'state': state,
    };
  }
}

class OkfQualityRunRequest {
  final String spaceId;
  final String? profile;

  OkfQualityRunRequest({
    required this.spaceId,
    this.profile
  });

  factory OkfQualityRunRequest.fromJson(Map<String, dynamic> json) {
    return OkfQualityRunRequest(
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('OkfQualityRunRequest.spaceId is required');
        }
        return value;
      })(),
      profile: json['profile']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'spaceId': spaceId,
      'profile': profile,
    };
  }
}

class KnowledgeBrowserNode {
  final String id;
  final String nodeType;
  final String name;
  final String? parentId;
  final String path;
  final String? driveSpaceId;
  final String? driveNodeId;
  final String? documentId;
  final String? documentVersionId;
  final String? conceptId;
  final String? conceptRevisionId;
  final String? mimeType;
  final String? sizeBytes;
  final String? ingestState;
  final String? parseState;
  final String? indexState;
  final String? okfState;
  final String? childrenCount;
  final String updatedAt;
  final String? driveStorageProviderId;
  final String? driveBucket;
  final String? driveObjectKey;
  final KnowledgeBrowserNodePermissions permissions;

  KnowledgeBrowserNode({
    required this.id,
    required this.nodeType,
    required this.name,
    this.parentId,
    required this.path,
    this.driveSpaceId,
    this.driveNodeId,
    this.documentId,
    this.documentVersionId,
    this.conceptId,
    this.conceptRevisionId,
    this.mimeType,
    this.sizeBytes,
    this.ingestState,
    this.parseState,
    this.indexState,
    this.okfState,
    this.childrenCount,
    required this.updatedAt,
    this.driveStorageProviderId,
    this.driveBucket,
    this.driveObjectKey,
    required this.permissions
  });

  factory KnowledgeBrowserNode.fromJson(Map<String, dynamic> json) {
    return KnowledgeBrowserNode(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeBrowserNode.id is required');
        }
        return value;
      })(),
      nodeType: (() {
        final value = json['nodeType']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeBrowserNode.nodeType is required');
        }
        return value;
      })(),
      name: (() {
        final value = json['name']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeBrowserNode.name is required');
        }
        return value;
      })(),
      parentId: json['parentId']?.toString(),
      path: (() {
        final value = json['path']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeBrowserNode.path is required');
        }
        return value;
      })(),
      driveSpaceId: json['driveSpaceId']?.toString(),
      driveNodeId: json['driveNodeId']?.toString(),
      documentId: json['documentId']?.toString(),
      documentVersionId: json['documentVersionId']?.toString(),
      conceptId: json['conceptId']?.toString(),
      conceptRevisionId: json['conceptRevisionId']?.toString(),
      mimeType: json['mimeType']?.toString(),
      sizeBytes: json['sizeBytes']?.toString(),
      ingestState: json['ingestState']?.toString(),
      parseState: json['parseState']?.toString(),
      indexState: json['indexState']?.toString(),
      okfState: json['okfState']?.toString(),
      childrenCount: json['childrenCount']?.toString(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeBrowserNode.updatedAt is required');
        }
        return value;
      })(),
      driveStorageProviderId: json['driveStorageProviderId']?.toString(),
      driveBucket: json['driveBucket']?.toString(),
      driveObjectKey: json['driveObjectKey']?.toString(),
      permissions: (() {
        final map = _sdkworkAsMap(json['permissions']);
        if (map == null) {
          throw FormatException('KnowledgeBrowserNode.permissions is required');
        }
        return KnowledgeBrowserNodePermissions.fromJson(map);
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'nodeType': nodeType,
      'name': name,
      'parentId': parentId,
      'path': path,
      'driveSpaceId': driveSpaceId,
      'driveNodeId': driveNodeId,
      'documentId': documentId,
      'documentVersionId': documentVersionId,
      'conceptId': conceptId,
      'conceptRevisionId': conceptRevisionId,
      'mimeType': mimeType,
      'sizeBytes': sizeBytes,
      'ingestState': ingestState,
      'parseState': parseState,
      'indexState': indexState,
      'okfState': okfState,
      'childrenCount': childrenCount,
      'updatedAt': updatedAt,
      'driveStorageProviderId': driveStorageProviderId,
      'driveBucket': driveBucket,
      'driveObjectKey': driveObjectKey,
      'permissions': permissions.toJson(),
    };
  }
}

class KnowledgeBrowserNodePermissions {
  final bool canRead;
  final bool canUpload;
  final bool canRename;
  final bool canMove;
  final bool canDelete;
  final bool canReview;
  final bool canPublish;

  KnowledgeBrowserNodePermissions({
    required this.canRead,
    required this.canUpload,
    required this.canRename,
    required this.canMove,
    required this.canDelete,
    required this.canReview,
    required this.canPublish
  });

  factory KnowledgeBrowserNodePermissions.fromJson(Map<String, dynamic> json) {
    return KnowledgeBrowserNodePermissions(
      canRead: (() {
        final value = json['canRead'];
        if (value is! bool) {
          throw FormatException('KnowledgeBrowserNodePermissions.canRead is required');
        }
        return value;
      })(),
      canUpload: (() {
        final value = json['canUpload'];
        if (value is! bool) {
          throw FormatException('KnowledgeBrowserNodePermissions.canUpload is required');
        }
        return value;
      })(),
      canRename: (() {
        final value = json['canRename'];
        if (value is! bool) {
          throw FormatException('KnowledgeBrowserNodePermissions.canRename is required');
        }
        return value;
      })(),
      canMove: (() {
        final value = json['canMove'];
        if (value is! bool) {
          throw FormatException('KnowledgeBrowserNodePermissions.canMove is required');
        }
        return value;
      })(),
      canDelete: (() {
        final value = json['canDelete'];
        if (value is! bool) {
          throw FormatException('KnowledgeBrowserNodePermissions.canDelete is required');
        }
        return value;
      })(),
      canReview: (() {
        final value = json['canReview'];
        if (value is! bool) {
          throw FormatException('KnowledgeBrowserNodePermissions.canReview is required');
        }
        return value;
      })(),
      canPublish: (() {
        final value = json['canPublish'];
        if (value is! bool) {
          throw FormatException('KnowledgeBrowserNodePermissions.canPublish is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'canRead': canRead,
      'canUpload': canUpload,
      'canRename': canRename,
      'canMove': canMove,
      'canDelete': canDelete,
      'canReview': canReview,
      'canPublish': canPublish,
    };
  }
}

class KnowledgeFilter {
  final String key;
  final String value;

  KnowledgeFilter({
    required this.key,
    required this.value
  });

  factory KnowledgeFilter.fromJson(Map<String, dynamic> json) {
    return KnowledgeFilter(
      key: (() {
        final value = json['key']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeFilter.key is required');
        }
        return value;
      })(),
      value: (() {
        final value = json['value']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeFilter.value is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'key': key,
      'value': value,
    };
  }
}

class KnowledgeRetrievalBinding {
  final String spaceId;
  final List<KnowledgeFilter>? sourceFilter;
  final List<KnowledgeFilter>? documentFilter;
  final int priority;
  final int? topK;
  final double? minScore;

  KnowledgeRetrievalBinding({
    required this.spaceId,
    this.sourceFilter,
    this.documentFilter,
    required this.priority,
    this.topK,
    this.minScore
  });

  factory KnowledgeRetrievalBinding.fromJson(Map<String, dynamic> json) {
    return KnowledgeRetrievalBinding(
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeRetrievalBinding.spaceId is required');
        }
        return value;
      })(),
      sourceFilter: (() {
        final list = _sdkworkAsList(json['sourceFilter']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeFilter.fromJson(map);
      })())
            .whereType<KnowledgeFilter>()
            .toList();
      })(),
      documentFilter: (() {
        final list = _sdkworkAsList(json['documentFilter']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeFilter.fromJson(map);
      })())
            .whereType<KnowledgeFilter>()
            .toList();
      })(),
      priority: (() {
        final value = json['priority'];
        if (value is! int) {
          throw FormatException('KnowledgeRetrievalBinding.priority is required');
        }
        return value;
      })(),
      topK: json['topK'] is int ? json['topK'] : null,
      minScore: json['minScore'] is num ? json['minScore'].toDouble() : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'spaceId': spaceId,
      'sourceFilter': sourceFilter?.map((item) => item.toJson()).toList(),
      'documentFilter': documentFilter?.map((item) => item.toJson()).toList(),
      'priority': priority,
      'topK': topK,
      'minScore': minScore,
    };
  }
}

class KnowledgeRetrievalRequest {
  final String query;
  final String? retrievalProfileId;
  final List<KnowledgeRetrievalBinding> bindings;
  final List<String>? methods;
  final int? topK;
  final bool includeCitations;
  final bool includeTrace;
  final int? contextBudgetTokens;
  final List<KnowledgeFilter>? metadata;

  KnowledgeRetrievalRequest({
    required this.query,
    this.retrievalProfileId,
    required this.bindings,
    this.methods,
    this.topK,
    required this.includeCitations,
    required this.includeTrace,
    this.contextBudgetTokens,
    this.metadata
  });

  factory KnowledgeRetrievalRequest.fromJson(Map<String, dynamic> json) {
    return KnowledgeRetrievalRequest(
      query: (() {
        final value = json['query']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeRetrievalRequest.query is required');
        }
        return value;
      })(),
      retrievalProfileId: json['retrievalProfileId']?.toString(),
      bindings: (() {
        final list = _sdkworkAsList(json['bindings']);
        if (list == null) {
          throw FormatException('KnowledgeRetrievalRequest.bindings is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeRetrievalBinding.fromJson(map);
      })())
            .whereType<KnowledgeRetrievalBinding>()
            .toList();
      })(),
      methods: (() {
        final list = _sdkworkAsList(json['methods']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      topK: json['topK'] is int ? json['topK'] : null,
      includeCitations: (() {
        final value = json['includeCitations'];
        if (value is! bool) {
          throw FormatException('KnowledgeRetrievalRequest.includeCitations is required');
        }
        return value;
      })(),
      includeTrace: (() {
        final value = json['includeTrace'];
        if (value is! bool) {
          throw FormatException('KnowledgeRetrievalRequest.includeTrace is required');
        }
        return value;
      })(),
      contextBudgetTokens: json['contextBudgetTokens'] is int ? json['contextBudgetTokens'] : null,
      metadata: (() {
        final list = _sdkworkAsList(json['metadata']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeFilter.fromJson(map);
      })())
            .whereType<KnowledgeFilter>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'query': query,
      'retrievalProfileId': retrievalProfileId,
      'bindings': bindings.map((item) => item.toJson()).toList(),
      'methods': methods?.map((item) => item).toList(),
      'topK': topK,
      'includeCitations': includeCitations,
      'includeTrace': includeTrace,
      'contextBudgetTokens': contextBudgetTokens,
      'metadata': metadata?.map((item) => item.toJson()).toList(),
    };
  }
}

class KnowledgeRetrievalTrace {
  final String retrievalTraceId;
  final String status;
  final String? latencyMs;
  final int resultCount;

  KnowledgeRetrievalTrace({
    required this.retrievalTraceId,
    required this.status,
    this.latencyMs,
    required this.resultCount
  });

  factory KnowledgeRetrievalTrace.fromJson(Map<String, dynamic> json) {
    return KnowledgeRetrievalTrace(
      retrievalTraceId: (() {
        final value = json['retrievalTraceId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeRetrievalTrace.retrievalTraceId is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeRetrievalTrace.status is required');
        }
        return value;
      })(),
      latencyMs: json['latencyMs']?.toString(),
      resultCount: (() {
        final value = json['resultCount'];
        if (value is! int) {
          throw FormatException('KnowledgeRetrievalTrace.resultCount is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'retrievalTraceId': retrievalTraceId,
      'status': status,
      'latencyMs': latencyMs,
      'resultCount': resultCount,
    };
  }
}

class KnowledgeCitation {
  final String documentId;
  final String? documentVersionId;
  final String? chunkId;
  final String title;
  final String? sourceUri;
  final String? locator;
  final double? score;

  KnowledgeCitation({
    required this.documentId,
    this.documentVersionId,
    this.chunkId,
    required this.title,
    this.sourceUri,
    this.locator,
    this.score
  });

  factory KnowledgeCitation.fromJson(Map<String, dynamic> json) {
    return KnowledgeCitation(
      documentId: (() {
        final value = json['documentId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeCitation.documentId is required');
        }
        return value;
      })(),
      documentVersionId: json['documentVersionId']?.toString(),
      chunkId: json['chunkId']?.toString(),
      title: (() {
        final value = json['title']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeCitation.title is required');
        }
        return value;
      })(),
      sourceUri: json['sourceUri']?.toString(),
      locator: json['locator']?.toString(),
      score: json['score'] is num ? json['score'].toDouble() : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'documentId': documentId,
      'documentVersionId': documentVersionId,
      'chunkId': chunkId,
      'title': title,
      'sourceUri': sourceUri,
      'locator': locator,
      'score': score,
    };
  }
}

class KnowledgeContextFragment {
  final String chunkId;
  final String documentId;
  final String? documentVersionId;
  final String spaceId;
  final String title;
  final String content;
  final double? score;
  final int rank;
  final int? tokenCount;
  final String retrievalMethod;
  final KnowledgeCitation? citation;

  KnowledgeContextFragment({
    required this.chunkId,
    required this.documentId,
    this.documentVersionId,
    required this.spaceId,
    required this.title,
    required this.content,
    this.score,
    required this.rank,
    this.tokenCount,
    required this.retrievalMethod,
    this.citation
  });

  factory KnowledgeContextFragment.fromJson(Map<String, dynamic> json) {
    return KnowledgeContextFragment(
      chunkId: (() {
        final value = json['chunkId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeContextFragment.chunkId is required');
        }
        return value;
      })(),
      documentId: (() {
        final value = json['documentId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeContextFragment.documentId is required');
        }
        return value;
      })(),
      documentVersionId: json['documentVersionId']?.toString(),
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeContextFragment.spaceId is required');
        }
        return value;
      })(),
      title: (() {
        final value = json['title']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeContextFragment.title is required');
        }
        return value;
      })(),
      content: (() {
        final value = json['content']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeContextFragment.content is required');
        }
        return value;
      })(),
      score: json['score'] is num ? json['score'].toDouble() : null,
      rank: (() {
        final value = json['rank'];
        if (value is! int) {
          throw FormatException('KnowledgeContextFragment.rank is required');
        }
        return value;
      })(),
      tokenCount: json['tokenCount'] is int ? json['tokenCount'] : null,
      retrievalMethod: (() {
        final value = json['retrievalMethod']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeContextFragment.retrievalMethod is required');
        }
        return value;
      })(),
      citation: (() {
        final map = _sdkworkAsMap(json['citation']);
        return map == null ? null : KnowledgeCitation.fromJson(map);
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'chunkId': chunkId,
      'documentId': documentId,
      'documentVersionId': documentVersionId,
      'spaceId': spaceId,
      'title': title,
      'content': content,
      'score': score,
      'rank': rank,
      'tokenCount': tokenCount,
      'retrievalMethod': retrievalMethod,
      'citation': citation?.toJson(),
    };
  }
}

class KnowledgeRetrievalResult {
  final String retrievalId;
  final KnowledgeRetrievalTrace? trace;
  final List<KnowledgeContextFragment> hits;

  KnowledgeRetrievalResult({
    required this.retrievalId,
    this.trace,
    required this.hits
  });

  factory KnowledgeRetrievalResult.fromJson(Map<String, dynamic> json) {
    return KnowledgeRetrievalResult(
      retrievalId: (() {
        final value = json['retrievalId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeRetrievalResult.retrievalId is required');
        }
        return value;
      })(),
      trace: (() {
        final map = _sdkworkAsMap(json['trace']);
        return map == null ? null : KnowledgeRetrievalTrace.fromJson(map);
      })(),
      hits: (() {
        final list = _sdkworkAsList(json['hits']);
        if (list == null) {
          throw FormatException('KnowledgeRetrievalResult.hits is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeContextFragment.fromJson(map);
      })())
            .whereType<KnowledgeContextFragment>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'retrievalId': retrievalId,
      'trace': trace?.toJson(),
      'hits': hits.map((item) => item.toJson()).toList(),
    };
  }
}

class KnowledgeContextPackRequest {
  final String query;
  final String? retrievalProfileId;
  final List<KnowledgeRetrievalBinding> bindings;
  final int contextBudgetTokens;
  final bool includeCitations;
  final String? memoryPolicyRef;

  KnowledgeContextPackRequest({
    required this.query,
    this.retrievalProfileId,
    required this.bindings,
    required this.contextBudgetTokens,
    required this.includeCitations,
    this.memoryPolicyRef
  });

  factory KnowledgeContextPackRequest.fromJson(Map<String, dynamic> json) {
    return KnowledgeContextPackRequest(
      query: (() {
        final value = json['query']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeContextPackRequest.query is required');
        }
        return value;
      })(),
      retrievalProfileId: json['retrievalProfileId']?.toString(),
      bindings: (() {
        final list = _sdkworkAsList(json['bindings']);
        if (list == null) {
          throw FormatException('KnowledgeContextPackRequest.bindings is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeRetrievalBinding.fromJson(map);
      })())
            .whereType<KnowledgeRetrievalBinding>()
            .toList();
      })(),
      contextBudgetTokens: (() {
        final value = json['contextBudgetTokens'];
        if (value is! int) {
          throw FormatException('KnowledgeContextPackRequest.contextBudgetTokens is required');
        }
        return value;
      })(),
      includeCitations: (() {
        final value = json['includeCitations'];
        if (value is! bool) {
          throw FormatException('KnowledgeContextPackRequest.includeCitations is required');
        }
        return value;
      })(),
      memoryPolicyRef: json['memoryPolicyRef']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'query': query,
      'retrievalProfileId': retrievalProfileId,
      'bindings': bindings.map((item) => item.toJson()).toList(),
      'contextBudgetTokens': contextBudgetTokens,
      'includeCitations': includeCitations,
      'memoryPolicyRef': memoryPolicyRef,
    };
  }
}

class KnowledgeContextPack {
  final String contextPackId;
  final String? retrievalId;
  final String query;
  final List<KnowledgeContextFragment> fragments;
  final int estimatedTokens;
  final List<KnowledgeCitation> citations;
  final bool truncated;
  final List<KnowledgeMemoryContextFragment> memoryFragments;

  KnowledgeContextPack({
    required this.contextPackId,
    this.retrievalId,
    required this.query,
    required this.fragments,
    required this.estimatedTokens,
    required this.citations,
    required this.truncated,
    required this.memoryFragments
  });

  factory KnowledgeContextPack.fromJson(Map<String, dynamic> json) {
    return KnowledgeContextPack(
      contextPackId: (() {
        final value = json['contextPackId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeContextPack.contextPackId is required');
        }
        return value;
      })(),
      retrievalId: json['retrievalId']?.toString(),
      query: (() {
        final value = json['query']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeContextPack.query is required');
        }
        return value;
      })(),
      fragments: (() {
        final list = _sdkworkAsList(json['fragments']);
        if (list == null) {
          throw FormatException('KnowledgeContextPack.fragments is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeContextFragment.fromJson(map);
      })())
            .whereType<KnowledgeContextFragment>()
            .toList();
      })(),
      estimatedTokens: (() {
        final value = json['estimatedTokens'];
        if (value is! int) {
          throw FormatException('KnowledgeContextPack.estimatedTokens is required');
        }
        return value;
      })(),
      citations: (() {
        final list = _sdkworkAsList(json['citations']);
        if (list == null) {
          throw FormatException('KnowledgeContextPack.citations is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeCitation.fromJson(map);
      })())
            .whereType<KnowledgeCitation>()
            .toList();
      })(),
      truncated: (() {
        final value = json['truncated'];
        if (value is! bool) {
          throw FormatException('KnowledgeContextPack.truncated is required');
        }
        return value;
      })(),
      memoryFragments: (() {
        final list = _sdkworkAsList(json['memoryFragments']);
        if (list == null) {
          throw FormatException('KnowledgeContextPack.memoryFragments is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeMemoryContextFragment.fromJson(map);
      })())
            .whereType<KnowledgeMemoryContextFragment>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'contextPackId': contextPackId,
      'retrievalId': retrievalId,
      'query': query,
      'fragments': fragments.map((item) => item.toJson()).toList(),
      'estimatedTokens': estimatedTokens,
      'citations': citations.map((item) => item.toJson()).toList(),
      'truncated': truncated,
      'memoryFragments': memoryFragments.map((item) => item.toJson()).toList(),
    };
  }
}

class KnowledgeAgentChatMessage {
  final String role;
  final String content;

  KnowledgeAgentChatMessage({
    required this.role,
    required this.content
  });

  factory KnowledgeAgentChatMessage.fromJson(Map<String, dynamic> json) {
    return KnowledgeAgentChatMessage(
      role: (() {
        final value = json['role']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentChatMessage.role is required');
        }
        return value;
      })(),
      content: (() {
        final value = json['content']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentChatMessage.content is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'role': role,
      'content': content,
    };
  }
}

class KnowledgeAgentChatRequest {
  final String message;
  final List<KnowledgeAgentChatMessage>? history;
  final String? mode;
  final String? sessionId;
  final String? modelProviderId;
  final String? modelId;
  final String? agentImplementationId;

  KnowledgeAgentChatRequest({
    required this.message,
    this.history,
    this.mode,
    this.sessionId,
    this.modelProviderId,
    this.modelId,
    this.agentImplementationId
  });

  factory KnowledgeAgentChatRequest.fromJson(Map<String, dynamic> json) {
    return KnowledgeAgentChatRequest(
      message: (() {
        final value = json['message']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentChatRequest.message is required');
        }
        return value;
      })(),
      history: (() {
        final list = _sdkworkAsList(json['history']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeAgentChatMessage.fromJson(map);
      })())
            .whereType<KnowledgeAgentChatMessage>()
            .toList();
      })(),
      mode: json['mode']?.toString(),
      sessionId: json['sessionId']?.toString(),
      modelProviderId: json['modelProviderId']?.toString(),
      modelId: json['modelId']?.toString(),
      agentImplementationId: json['agentImplementationId']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'message': message,
      'history': history?.map((item) => item.toJson()).toList(),
      'mode': mode,
      'sessionId': sessionId,
      'modelProviderId': modelProviderId,
      'modelId': modelId,
      'agentImplementationId': agentImplementationId,
    };
  }
}

class KnowledgeAgentChatCitation {
  final String? documentId;
  final String? conceptId;
  final String title;
  final String? sourceUri;
  final String? logicalPath;
  final String? locator;
  final double? score;
  final String? snippet;

  KnowledgeAgentChatCitation({
    this.documentId,
    this.conceptId,
    required this.title,
    this.sourceUri,
    this.logicalPath,
    this.locator,
    this.score,
    this.snippet
  });

  factory KnowledgeAgentChatCitation.fromJson(Map<String, dynamic> json) {
    return KnowledgeAgentChatCitation(
      documentId: json['documentId']?.toString(),
      conceptId: json['conceptId']?.toString(),
      title: (() {
        final value = json['title']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentChatCitation.title is required');
        }
        return value;
      })(),
      sourceUri: json['sourceUri']?.toString(),
      logicalPath: json['logicalPath']?.toString(),
      locator: json['locator']?.toString(),
      score: json['score'] is num ? json['score'].toDouble() : null,
      snippet: json['snippet']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'documentId': documentId,
      'conceptId': conceptId,
      'title': title,
      'sourceUri': sourceUri,
      'logicalPath': logicalPath,
      'locator': locator,
      'score': score,
      'snippet': snippet,
    };
  }
}

class KnowledgeAgentChatResponse {
  final String chatId;
  final String answer;
  final String mode;
  final String agentImplementationId;
  final String modelProviderId;
  final String modelId;
  final List<KnowledgeAgentChatCitation> citations;
  final String? retrievalId;
  final String? sessionId;

  KnowledgeAgentChatResponse({
    required this.chatId,
    required this.answer,
    required this.mode,
    required this.agentImplementationId,
    required this.modelProviderId,
    required this.modelId,
    required this.citations,
    this.retrievalId,
    this.sessionId
  });

  factory KnowledgeAgentChatResponse.fromJson(Map<String, dynamic> json) {
    return KnowledgeAgentChatResponse(
      chatId: (() {
        final value = json['chatId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentChatResponse.chatId is required');
        }
        return value;
      })(),
      answer: (() {
        final value = json['answer']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentChatResponse.answer is required');
        }
        return value;
      })(),
      mode: (() {
        final value = json['mode']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentChatResponse.mode is required');
        }
        return value;
      })(),
      agentImplementationId: (() {
        final value = json['agentImplementationId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentChatResponse.agentImplementationId is required');
        }
        return value;
      })(),
      modelProviderId: (() {
        final value = json['modelProviderId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentChatResponse.modelProviderId is required');
        }
        return value;
      })(),
      modelId: (() {
        final value = json['modelId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentChatResponse.modelId is required');
        }
        return value;
      })(),
      citations: (() {
        final list = _sdkworkAsList(json['citations']);
        if (list == null) {
          throw FormatException('KnowledgeAgentChatResponse.citations is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeAgentChatCitation.fromJson(map);
      })())
            .whereType<KnowledgeAgentChatCitation>()
            .toList();
      })(),
      retrievalId: json['retrievalId']?.toString(),
      sessionId: json['sessionId']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'chatId': chatId,
      'answer': answer,
      'mode': mode,
      'agentImplementationId': agentImplementationId,
      'modelProviderId': modelProviderId,
      'modelId': modelId,
      'citations': citations.map((item) => item.toJson()).toList(),
      'retrievalId': retrievalId,
      'sessionId': sessionId,
    };
  }
}

class KnowledgeAgentBinding {
  final String bindingId;
  final String profileId;
  final String tenantId;
  final String spaceId;
  final List<KnowledgeFilter>? sourceFilter;
  final List<KnowledgeFilter>? documentFilter;
  final int priority;
  final int? topK;
  final double? minScore;
  final bool enabled;

  KnowledgeAgentBinding({
    required this.bindingId,
    required this.profileId,
    required this.tenantId,
    required this.spaceId,
    this.sourceFilter,
    this.documentFilter,
    required this.priority,
    this.topK,
    this.minScore,
    required this.enabled
  });

  factory KnowledgeAgentBinding.fromJson(Map<String, dynamic> json) {
    return KnowledgeAgentBinding(
      bindingId: (() {
        final value = json['bindingId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentBinding.bindingId is required');
        }
        return value;
      })(),
      profileId: (() {
        final value = json['profileId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentBinding.profileId is required');
        }
        return value;
      })(),
      tenantId: (() {
        final value = json['tenantId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentBinding.tenantId is required');
        }
        return value;
      })(),
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentBinding.spaceId is required');
        }
        return value;
      })(),
      sourceFilter: (() {
        final list = _sdkworkAsList(json['sourceFilter']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeFilter.fromJson(map);
      })())
            .whereType<KnowledgeFilter>()
            .toList();
      })(),
      documentFilter: (() {
        final list = _sdkworkAsList(json['documentFilter']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeFilter.fromJson(map);
      })())
            .whereType<KnowledgeFilter>()
            .toList();
      })(),
      priority: (() {
        final value = json['priority'];
        if (value is! int) {
          throw FormatException('KnowledgeAgentBinding.priority is required');
        }
        return value;
      })(),
      topK: json['topK'] is int ? json['topK'] : null,
      minScore: json['minScore'] is num ? json['minScore'].toDouble() : null,
      enabled: (() {
        final value = json['enabled'];
        if (value is! bool) {
          throw FormatException('KnowledgeAgentBinding.enabled is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'bindingId': bindingId,
      'profileId': profileId,
      'tenantId': tenantId,
      'spaceId': spaceId,
      'sourceFilter': sourceFilter?.map((item) => item.toJson()).toList(),
      'documentFilter': documentFilter?.map((item) => item.toJson()).toList(),
      'priority': priority,
      'topK': topK,
      'minScore': minScore,
      'enabled': enabled,
    };
  }
}

class KnowledgeAgentBindingRequest {
  final String profileId;
  final String spaceId;
  final List<KnowledgeFilter>? sourceFilter;
  final List<KnowledgeFilter>? documentFilter;
  final int priority;
  final int? topK;
  final double? minScore;
  final bool enabled;

  KnowledgeAgentBindingRequest({
    required this.profileId,
    required this.spaceId,
    this.sourceFilter,
    this.documentFilter,
    required this.priority,
    this.topK,
    this.minScore,
    required this.enabled
  });

  factory KnowledgeAgentBindingRequest.fromJson(Map<String, dynamic> json) {
    return KnowledgeAgentBindingRequest(
      profileId: (() {
        final value = json['profileId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentBindingRequest.profileId is required');
        }
        return value;
      })(),
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentBindingRequest.spaceId is required');
        }
        return value;
      })(),
      sourceFilter: (() {
        final list = _sdkworkAsList(json['sourceFilter']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeFilter.fromJson(map);
      })())
            .whereType<KnowledgeFilter>()
            .toList();
      })(),
      documentFilter: (() {
        final list = _sdkworkAsList(json['documentFilter']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeFilter.fromJson(map);
      })())
            .whereType<KnowledgeFilter>()
            .toList();
      })(),
      priority: (() {
        final value = json['priority'];
        if (value is! int) {
          throw FormatException('KnowledgeAgentBindingRequest.priority is required');
        }
        return value;
      })(),
      topK: json['topK'] is int ? json['topK'] : null,
      minScore: json['minScore'] is num ? json['minScore'].toDouble() : null,
      enabled: (() {
        final value = json['enabled'];
        if (value is! bool) {
          throw FormatException('KnowledgeAgentBindingRequest.enabled is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'profileId': profileId,
      'spaceId': spaceId,
      'sourceFilter': sourceFilter?.map((item) => item.toJson()).toList(),
      'documentFilter': documentFilter?.map((item) => item.toJson()).toList(),
      'priority': priority,
      'topK': topK,
      'minScore': minScore,
      'enabled': enabled,
    };
  }
}

class KnowledgeAgentProfile {
  final String profileId;
  final String tenantId;
  final String name;
  final String? description;
  final String systemInstruction;
  final String modelProviderId;
  final String modelId;
  final String? modelParameters;
  final String? retrievalProfileId;
  final String? citationPolicy;
  final String? memoryPolicyRef;
  final String? toolPolicyRef;
  final String? answerPolicy;
  final String? knowledgeMode;
  final String? agentImplementationId;
  final String status;
  final List<KnowledgeAgentBinding> bindings;

  KnowledgeAgentProfile({
    required this.profileId,
    required this.tenantId,
    required this.name,
    this.description,
    required this.systemInstruction,
    required this.modelProviderId,
    required this.modelId,
    this.modelParameters,
    this.retrievalProfileId,
    this.citationPolicy,
    this.memoryPolicyRef,
    this.toolPolicyRef,
    this.answerPolicy,
    this.knowledgeMode,
    this.agentImplementationId,
    required this.status,
    required this.bindings
  });

  factory KnowledgeAgentProfile.fromJson(Map<String, dynamic> json) {
    return KnowledgeAgentProfile(
      profileId: (() {
        final value = json['profileId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentProfile.profileId is required');
        }
        return value;
      })(),
      tenantId: (() {
        final value = json['tenantId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentProfile.tenantId is required');
        }
        return value;
      })(),
      name: (() {
        final value = json['name']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentProfile.name is required');
        }
        return value;
      })(),
      description: json['description']?.toString(),
      systemInstruction: (() {
        final value = json['systemInstruction']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentProfile.systemInstruction is required');
        }
        return value;
      })(),
      modelProviderId: (() {
        final value = json['modelProviderId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentProfile.modelProviderId is required');
        }
        return value;
      })(),
      modelId: (() {
        final value = json['modelId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentProfile.modelId is required');
        }
        return value;
      })(),
      modelParameters: json['modelParameters']?.toString(),
      retrievalProfileId: json['retrievalProfileId']?.toString(),
      citationPolicy: json['citationPolicy']?.toString(),
      memoryPolicyRef: json['memoryPolicyRef']?.toString(),
      toolPolicyRef: json['toolPolicyRef']?.toString(),
      answerPolicy: json['answerPolicy']?.toString(),
      knowledgeMode: json['knowledgeMode']?.toString(),
      agentImplementationId: json['agentImplementationId']?.toString(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentProfile.status is required');
        }
        return value;
      })(),
      bindings: (() {
        final list = _sdkworkAsList(json['bindings']);
        if (list == null) {
          throw FormatException('KnowledgeAgentProfile.bindings is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeAgentBinding.fromJson(map);
      })())
            .whereType<KnowledgeAgentBinding>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'profileId': profileId,
      'tenantId': tenantId,
      'name': name,
      'description': description,
      'systemInstruction': systemInstruction,
      'modelProviderId': modelProviderId,
      'modelId': modelId,
      'modelParameters': modelParameters,
      'retrievalProfileId': retrievalProfileId,
      'citationPolicy': citationPolicy,
      'memoryPolicyRef': memoryPolicyRef,
      'toolPolicyRef': toolPolicyRef,
      'answerPolicy': answerPolicy,
      'knowledgeMode': knowledgeMode,
      'agentImplementationId': agentImplementationId,
      'status': status,
      'bindings': bindings.map((item) => item.toJson()).toList(),
    };
  }
}

class KnowledgeAgentProfileRequest {
  final String name;
  final String? description;
  final String systemInstruction;
  final String modelProviderId;
  final String modelId;
  final String? modelParameters;
  final String? retrievalProfileId;
  final String? citationPolicy;
  final String? memoryPolicyRef;
  final String? toolPolicyRef;
  final String? answerPolicy;
  final String? knowledgeMode;
  final String? agentImplementationId;
  final String status;

  KnowledgeAgentProfileRequest({
    required this.name,
    this.description,
    required this.systemInstruction,
    required this.modelProviderId,
    required this.modelId,
    this.modelParameters,
    this.retrievalProfileId,
    this.citationPolicy,
    this.memoryPolicyRef,
    this.toolPolicyRef,
    this.answerPolicy,
    this.knowledgeMode,
    this.agentImplementationId,
    required this.status
  });

  factory KnowledgeAgentProfileRequest.fromJson(Map<String, dynamic> json) {
    return KnowledgeAgentProfileRequest(
      name: (() {
        final value = json['name']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentProfileRequest.name is required');
        }
        return value;
      })(),
      description: json['description']?.toString(),
      systemInstruction: (() {
        final value = json['systemInstruction']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentProfileRequest.systemInstruction is required');
        }
        return value;
      })(),
      modelProviderId: (() {
        final value = json['modelProviderId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentProfileRequest.modelProviderId is required');
        }
        return value;
      })(),
      modelId: (() {
        final value = json['modelId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentProfileRequest.modelId is required');
        }
        return value;
      })(),
      modelParameters: json['modelParameters']?.toString(),
      retrievalProfileId: json['retrievalProfileId']?.toString(),
      citationPolicy: json['citationPolicy']?.toString(),
      memoryPolicyRef: json['memoryPolicyRef']?.toString(),
      toolPolicyRef: json['toolPolicyRef']?.toString(),
      answerPolicy: json['answerPolicy']?.toString(),
      knowledgeMode: json['knowledgeMode']?.toString(),
      agentImplementationId: json['agentImplementationId']?.toString(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeAgentProfileRequest.status is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'name': name,
      'description': description,
      'systemInstruction': systemInstruction,
      'modelProviderId': modelProviderId,
      'modelId': modelId,
      'modelParameters': modelParameters,
      'retrievalProfileId': retrievalProfileId,
      'citationPolicy': citationPolicy,
      'memoryPolicyRef': memoryPolicyRef,
      'toolPolicyRef': toolPolicyRef,
      'answerPolicy': answerPolicy,
      'knowledgeMode': knowledgeMode,
      'agentImplementationId': agentImplementationId,
      'status': status,
    };
  }
}

class KnowledgeMemoryContextFragment {
  final String memoryId;
  final String? title;
  final String content;
  final double? score;
  final int rank;
  final int? tokenCount;
  final String? sourceUri;
  final String? policyRef;

  KnowledgeMemoryContextFragment({
    required this.memoryId,
    this.title,
    required this.content,
    this.score,
    required this.rank,
    this.tokenCount,
    this.sourceUri,
    this.policyRef
  });

  factory KnowledgeMemoryContextFragment.fromJson(Map<String, dynamic> json) {
    return KnowledgeMemoryContextFragment(
      memoryId: (() {
        final value = json['memoryId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeMemoryContextFragment.memoryId is required');
        }
        return value;
      })(),
      title: json['title']?.toString(),
      content: (() {
        final value = json['content']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeMemoryContextFragment.content is required');
        }
        return value;
      })(),
      score: json['score'] is num ? json['score'].toDouble() : null,
      rank: (() {
        final value = json['rank'];
        if (value is! int) {
          throw FormatException('KnowledgeMemoryContextFragment.rank is required');
        }
        return value;
      })(),
      tokenCount: json['tokenCount'] is int ? json['tokenCount'] : null,
      sourceUri: json['sourceUri']?.toString(),
      policyRef: json['policyRef']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'memoryId': memoryId,
      'title': title,
      'content': content,
      'score': score,
      'rank': rank,
      'tokenCount': tokenCount,
      'sourceUri': sourceUri,
      'policyRef': policyRef,
    };
  }
}

class KnowledgeSpaceContextBinding {
  final String id;
  final String tenantId;
  final String spaceId;
  final String contextType;
  final String contextId;
  final String? contextName;
  final String accessLevel;
  final String status;
  final String createdBy;
  final String createdAt;
  final String updatedAt;

  KnowledgeSpaceContextBinding({
    required this.id,
    required this.tenantId,
    required this.spaceId,
    required this.contextType,
    required this.contextId,
    this.contextName,
    required this.accessLevel,
    required this.status,
    required this.createdBy,
    required this.createdAt,
    required this.updatedAt
  });

  factory KnowledgeSpaceContextBinding.fromJson(Map<String, dynamic> json) {
    return KnowledgeSpaceContextBinding(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeSpaceContextBinding.id is required');
        }
        return value;
      })(),
      tenantId: (() {
        final value = json['tenantId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeSpaceContextBinding.tenantId is required');
        }
        return value;
      })(),
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeSpaceContextBinding.spaceId is required');
        }
        return value;
      })(),
      contextType: (() {
        final value = json['contextType']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeSpaceContextBinding.contextType is required');
        }
        return value;
      })(),
      contextId: (() {
        final value = json['contextId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeSpaceContextBinding.contextId is required');
        }
        return value;
      })(),
      contextName: json['contextName']?.toString(),
      accessLevel: (() {
        final value = json['accessLevel']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeSpaceContextBinding.accessLevel is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeSpaceContextBinding.status is required');
        }
        return value;
      })(),
      createdBy: (() {
        final value = json['createdBy']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeSpaceContextBinding.createdBy is required');
        }
        return value;
      })(),
      createdAt: (() {
        final value = json['createdAt']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeSpaceContextBinding.createdAt is required');
        }
        return value;
      })(),
      updatedAt: (() {
        final value = json['updatedAt']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeSpaceContextBinding.updatedAt is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'tenantId': tenantId,
      'spaceId': spaceId,
      'contextType': contextType,
      'contextId': contextId,
      'contextName': contextName,
      'accessLevel': accessLevel,
      'status': status,
      'createdBy': createdBy,
      'createdAt': createdAt,
      'updatedAt': updatedAt,
    };
  }
}

class CreateKnowledgeSpaceContextBindingRequest {
  final String spaceId;
  final String contextType;
  final String contextId;
  final String? contextName;
  final String? accessLevel;

  CreateKnowledgeSpaceContextBindingRequest({
    required this.spaceId,
    required this.contextType,
    required this.contextId,
    this.contextName,
    this.accessLevel
  });

  factory CreateKnowledgeSpaceContextBindingRequest.fromJson(Map<String, dynamic> json) {
    return CreateKnowledgeSpaceContextBindingRequest(
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('CreateKnowledgeSpaceContextBindingRequest.spaceId is required');
        }
        return value;
      })(),
      contextType: (() {
        final value = json['contextType']?.toString();
        if (value == null) {
          throw FormatException('CreateKnowledgeSpaceContextBindingRequest.contextType is required');
        }
        return value;
      })(),
      contextId: (() {
        final value = json['contextId']?.toString();
        if (value == null) {
          throw FormatException('CreateKnowledgeSpaceContextBindingRequest.contextId is required');
        }
        return value;
      })(),
      contextName: json['contextName']?.toString(),
      accessLevel: json['accessLevel']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'spaceId': spaceId,
      'contextType': contextType,
      'contextId': contextId,
      'contextName': contextName,
      'accessLevel': accessLevel,
    };
  }
}

class UpdateKnowledgeSpaceContextBindingRequest {
  final String? contextName;
  final String? accessLevel;

  UpdateKnowledgeSpaceContextBindingRequest({
    this.contextName,
    this.accessLevel
  });

  factory UpdateKnowledgeSpaceContextBindingRequest.fromJson(Map<String, dynamic> json) {
    return UpdateKnowledgeSpaceContextBindingRequest(
      contextName: json['contextName']?.toString(),
      accessLevel: json['accessLevel']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'contextName': contextName,
      'accessLevel': accessLevel,
    };
  }
}

class KnowledgeSpaceMember {
  final String subjectType;
  final String subjectId;
  final String role;
  final bool inherited;

  KnowledgeSpaceMember({
    required this.subjectType,
    required this.subjectId,
    required this.role,
    required this.inherited
  });

  factory KnowledgeSpaceMember.fromJson(Map<String, dynamic> json) {
    return KnowledgeSpaceMember(
      subjectType: (() {
        final value = json['subjectType']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeSpaceMember.subjectType is required');
        }
        return value;
      })(),
      subjectId: (() {
        final value = json['subjectId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeSpaceMember.subjectId is required');
        }
        return value;
      })(),
      role: (() {
        final value = json['role']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeSpaceMember.role is required');
        }
        return value;
      })(),
      inherited: (() {
        final value = json['inherited'];
        if (value is! bool) {
          throw FormatException('KnowledgeSpaceMember.inherited is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'subjectType': subjectType,
      'subjectId': subjectId,
      'role': role,
      'inherited': inherited,
    };
  }
}

class GrantKnowledgeSpaceMemberRequest {
  final String subjectType;
  final String subjectId;
  final String role;

  GrantKnowledgeSpaceMemberRequest({
    required this.subjectType,
    required this.subjectId,
    required this.role
  });

  factory GrantKnowledgeSpaceMemberRequest.fromJson(Map<String, dynamic> json) {
    return GrantKnowledgeSpaceMemberRequest(
      subjectType: (() {
        final value = json['subjectType']?.toString();
        if (value == null) {
          throw FormatException('GrantKnowledgeSpaceMemberRequest.subjectType is required');
        }
        return value;
      })(),
      subjectId: (() {
        final value = json['subjectId']?.toString();
        if (value == null) {
          throw FormatException('GrantKnowledgeSpaceMemberRequest.subjectId is required');
        }
        return value;
      })(),
      role: (() {
        final value = json['role']?.toString();
        if (value == null) {
          throw FormatException('GrantKnowledgeSpaceMemberRequest.role is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'subjectType': subjectType,
      'subjectId': subjectId,
      'role': role,
    };
  }
}

class OkfConceptUpsertRequest {
  final String spaceId;
  final String conceptId;
  final String markdown;
  final bool publish;

  OkfConceptUpsertRequest({
    required this.spaceId,
    required this.conceptId,
    required this.markdown,
    required this.publish
  });

  factory OkfConceptUpsertRequest.fromJson(Map<String, dynamic> json) {
    return OkfConceptUpsertRequest(
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('OkfConceptUpsertRequest.spaceId is required');
        }
        return value;
      })(),
      conceptId: (() {
        final value = json['conceptId']?.toString();
        if (value == null) {
          throw FormatException('OkfConceptUpsertRequest.conceptId is required');
        }
        return value;
      })(),
      markdown: (() {
        final value = json['markdown']?.toString();
        if (value == null) {
          throw FormatException('OkfConceptUpsertRequest.markdown is required');
        }
        return value;
      })(),
      publish: (() {
        final value = json['publish'];
        if (value is! bool) {
          throw FormatException('OkfConceptUpsertRequest.publish is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'spaceId': spaceId,
      'conceptId': conceptId,
      'markdown': markdown,
      'publish': publish,
    };
  }
}

class OkfBundleImportRequest {
  final String spaceId;
  final String importType;
  final String? importId;

  OkfBundleImportRequest({
    required this.spaceId,
    required this.importType,
    this.importId
  });

  factory OkfBundleImportRequest.fromJson(Map<String, dynamic> json) {
    return OkfBundleImportRequest(
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('OkfBundleImportRequest.spaceId is required');
        }
        return value;
      })(),
      importType: (() {
        final value = json['importType']?.toString();
        if (value == null) {
          throw FormatException('OkfBundleImportRequest.importType is required');
        }
        return value;
      })(),
      importId: json['importId']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'spaceId': spaceId,
      'importType': importType,
      'importId': importId,
    };
  }
}

class OkfBundleImportResult {
  final int importedConceptCount;
  final List<String> skippedFiles;

  OkfBundleImportResult({
    required this.importedConceptCount,
    required this.skippedFiles
  });

  factory OkfBundleImportResult.fromJson(Map<String, dynamic> json) {
    return OkfBundleImportResult(
      importedConceptCount: (() {
        final value = json['importedConceptCount'];
        if (value is! int) {
          throw FormatException('OkfBundleImportResult.importedConceptCount is required');
        }
        return value;
      })(),
      skippedFiles: (() {
        final list = _sdkworkAsList(json['skippedFiles']);
        if (list == null) {
          throw FormatException('OkfBundleImportResult.skippedFiles is required');
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'importedConceptCount': importedConceptCount,
      'skippedFiles': skippedFiles.map((item) => item).toList(),
    };
  }
}

class KnowledgeWechatOfficialAccount {
  final String id;
  final String name;
  final String type;
  final String avatar;
  final String? description;
  final String appId;
  final String? appSecret;
  final String? serverUrl;
  final String? token;
  final String? encodingAesKey;
  final String? encryptMode;
  final String? domainVerifyFileName;
  final String? domainVerifyFileContent;
  final List<String>? jsSecureDomains;
  final List<String>? webAuthDomains;
  final List<String>? businessDomains;
  final String? group;

  KnowledgeWechatOfficialAccount({
    required this.id,
    required this.name,
    required this.type,
    required this.avatar,
    this.description,
    required this.appId,
    this.appSecret,
    this.serverUrl,
    this.token,
    this.encodingAesKey,
    this.encryptMode,
    this.domainVerifyFileName,
    this.domainVerifyFileContent,
    this.jsSecureDomains,
    this.webAuthDomains,
    this.businessDomains,
    this.group
  });

  factory KnowledgeWechatOfficialAccount.fromJson(Map<String, dynamic> json) {
    return KnowledgeWechatOfficialAccount(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWechatOfficialAccount.id is required');
        }
        return value;
      })(),
      name: (() {
        final value = json['name']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWechatOfficialAccount.name is required');
        }
        return value;
      })(),
      type: (() {
        final value = json['type']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWechatOfficialAccount.type is required');
        }
        return value;
      })(),
      avatar: (() {
        final value = json['avatar']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWechatOfficialAccount.avatar is required');
        }
        return value;
      })(),
      description: json['description']?.toString(),
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWechatOfficialAccount.appId is required');
        }
        return value;
      })(),
      appSecret: json['appSecret']?.toString(),
      serverUrl: json['serverUrl']?.toString(),
      token: json['token']?.toString(),
      encodingAesKey: json['encodingAesKey']?.toString(),
      encryptMode: json['encryptMode']?.toString(),
      domainVerifyFileName: json['domainVerifyFileName']?.toString(),
      domainVerifyFileContent: json['domainVerifyFileContent']?.toString(),
      jsSecureDomains: (() {
        final list = _sdkworkAsList(json['jsSecureDomains']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      webAuthDomains: (() {
        final list = _sdkworkAsList(json['webAuthDomains']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      businessDomains: (() {
        final list = _sdkworkAsList(json['businessDomains']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      group: json['group']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'name': name,
      'type': type,
      'avatar': avatar,
      'description': description,
      'appId': appId,
      'appSecret': appSecret,
      'serverUrl': serverUrl,
      'token': token,
      'encodingAesKey': encodingAesKey,
      'encryptMode': encryptMode,
      'domainVerifyFileName': domainVerifyFileName,
      'domainVerifyFileContent': domainVerifyFileContent,
      'jsSecureDomains': jsSecureDomains?.map((item) => item).toList(),
      'webAuthDomains': webAuthDomains?.map((item) => item).toList(),
      'businessDomains': businessDomains?.map((item) => item).toList(),
      'group': group,
    };
  }
}

class KnowledgeWechatOfficialAccountList {
  final List<KnowledgeWechatOfficialAccount> accounts;

  KnowledgeWechatOfficialAccountList({
    required this.accounts
  });

  factory KnowledgeWechatOfficialAccountList.fromJson(Map<String, dynamic> json) {
    return KnowledgeWechatOfficialAccountList(
      accounts: (() {
        final list = _sdkworkAsList(json['accounts']);
        if (list == null) {
          throw FormatException('KnowledgeWechatOfficialAccountList.accounts is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeWechatOfficialAccount.fromJson(map);
      })())
            .whereType<KnowledgeWechatOfficialAccount>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'accounts': accounts.map((item) => item.toJson()).toList(),
    };
  }
}

class KnowledgeWechatFanTag {
  final String id;
  final String name;
  final String fanCount;

  KnowledgeWechatFanTag({
    required this.id,
    required this.name,
    required this.fanCount
  });

  factory KnowledgeWechatFanTag.fromJson(Map<String, dynamic> json) {
    return KnowledgeWechatFanTag(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWechatFanTag.id is required');
        }
        return value;
      })(),
      name: (() {
        final value = json['name']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWechatFanTag.name is required');
        }
        return value;
      })(),
      fanCount: (() {
        final value = json['fanCount']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWechatFanTag.fanCount is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'name': name,
      'fanCount': fanCount,
    };
  }
}

class KnowledgeWechatReplaceOfficialAccountsRequest {
  final List<KnowledgeWechatOfficialAccount> accounts;

  KnowledgeWechatReplaceOfficialAccountsRequest({
    required this.accounts
  });

  factory KnowledgeWechatReplaceOfficialAccountsRequest.fromJson(Map<String, dynamic> json) {
    return KnowledgeWechatReplaceOfficialAccountsRequest(
      accounts: (() {
        final list = _sdkworkAsList(json['accounts']);
        if (list == null) {
          throw FormatException('KnowledgeWechatReplaceOfficialAccountsRequest.accounts is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeWechatOfficialAccount.fromJson(map);
      })())
            .whereType<KnowledgeWechatOfficialAccount>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'accounts': accounts.map((item) => item.toJson()).toList(),
    };
  }
}

class KnowledgeWechatApplet {
  final String id;
  final String name;
  final String appId;
  final String? originalId;
  final String? appSecret;
  final String path;
  final String avatar;
  final String? group;
  final String? description;
  final List<String>? requestDomain;
  final List<String>? socketDomain;
  final List<String>? uploadDomain;
  final List<String>? downloadDomain;
  final List<String>? udpDomain;
  final List<String>? tcpDomain;
  final List<String>? businessDomain;
  final String? domainVerifyFileName;
  final String? domainVerifyFileContent;
  final String? msgToken;
  final String? msgEncodingAeskey;
  final String? msgDataFormat;
  final String? msgEncryptMode;

  KnowledgeWechatApplet({
    required this.id,
    required this.name,
    required this.appId,
    this.originalId,
    this.appSecret,
    required this.path,
    required this.avatar,
    this.group,
    this.description,
    this.requestDomain,
    this.socketDomain,
    this.uploadDomain,
    this.downloadDomain,
    this.udpDomain,
    this.tcpDomain,
    this.businessDomain,
    this.domainVerifyFileName,
    this.domainVerifyFileContent,
    this.msgToken,
    this.msgEncodingAeskey,
    this.msgDataFormat,
    this.msgEncryptMode
  });

  factory KnowledgeWechatApplet.fromJson(Map<String, dynamic> json) {
    return KnowledgeWechatApplet(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWechatApplet.id is required');
        }
        return value;
      })(),
      name: (() {
        final value = json['name']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWechatApplet.name is required');
        }
        return value;
      })(),
      appId: (() {
        final value = json['appId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWechatApplet.appId is required');
        }
        return value;
      })(),
      originalId: json['originalId']?.toString(),
      appSecret: json['appSecret']?.toString(),
      path: (() {
        final value = json['path']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWechatApplet.path is required');
        }
        return value;
      })(),
      avatar: (() {
        final value = json['avatar']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWechatApplet.avatar is required');
        }
        return value;
      })(),
      group: json['group']?.toString(),
      description: json['description']?.toString(),
      requestDomain: (() {
        final list = _sdkworkAsList(json['requestDomain']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      socketDomain: (() {
        final list = _sdkworkAsList(json['socketDomain']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      uploadDomain: (() {
        final list = _sdkworkAsList(json['uploadDomain']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      downloadDomain: (() {
        final list = _sdkworkAsList(json['downloadDomain']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      udpDomain: (() {
        final list = _sdkworkAsList(json['udpDomain']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      tcpDomain: (() {
        final list = _sdkworkAsList(json['tcpDomain']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      businessDomain: (() {
        final list = _sdkworkAsList(json['businessDomain']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      domainVerifyFileName: json['domainVerifyFileName']?.toString(),
      domainVerifyFileContent: json['domainVerifyFileContent']?.toString(),
      msgToken: json['msgToken']?.toString(),
      msgEncodingAeskey: json['msgEncodingAESKey']?.toString(),
      msgDataFormat: json['msgDataFormat']?.toString(),
      msgEncryptMode: json['msgEncryptMode']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'name': name,
      'appId': appId,
      'originalId': originalId,
      'appSecret': appSecret,
      'path': path,
      'avatar': avatar,
      'group': group,
      'description': description,
      'requestDomain': requestDomain?.map((item) => item).toList(),
      'socketDomain': socketDomain?.map((item) => item).toList(),
      'uploadDomain': uploadDomain?.map((item) => item).toList(),
      'downloadDomain': downloadDomain?.map((item) => item).toList(),
      'udpDomain': udpDomain?.map((item) => item).toList(),
      'tcpDomain': tcpDomain?.map((item) => item).toList(),
      'businessDomain': businessDomain?.map((item) => item).toList(),
      'domainVerifyFileName': domainVerifyFileName,
      'domainVerifyFileContent': domainVerifyFileContent,
      'msgToken': msgToken,
      'msgEncodingAESKey': msgEncodingAeskey,
      'msgDataFormat': msgDataFormat,
      'msgEncryptMode': msgEncryptMode,
    };
  }
}

class KnowledgeWechatAppletList {
  final List<KnowledgeWechatApplet> applets;

  KnowledgeWechatAppletList({
    required this.applets
  });

  factory KnowledgeWechatAppletList.fromJson(Map<String, dynamic> json) {
    return KnowledgeWechatAppletList(
      applets: (() {
        final list = _sdkworkAsList(json['applets']);
        if (list == null) {
          throw FormatException('KnowledgeWechatAppletList.applets is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeWechatApplet.fromJson(map);
      })())
            .whereType<KnowledgeWechatApplet>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'applets': applets.map((item) => item.toJson()).toList(),
    };
  }
}

class KnowledgeWechatReplaceAppletsRequest {
  final List<KnowledgeWechatApplet> applets;

  KnowledgeWechatReplaceAppletsRequest({
    required this.applets
  });

  factory KnowledgeWechatReplaceAppletsRequest.fromJson(Map<String, dynamic> json) {
    return KnowledgeWechatReplaceAppletsRequest(
      applets: (() {
        final list = _sdkworkAsList(json['applets']);
        if (list == null) {
          throw FormatException('KnowledgeWechatReplaceAppletsRequest.applets is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeWechatApplet.fromJson(map);
      })())
            .whereType<KnowledgeWechatApplet>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'applets': applets.map((item) => item.toJson()).toList(),
    };
  }
}

class KnowledgeWechatArticle {
  final String id;
  final String title;
  final String author;
  final String? content;
  final String? cover;
  final String? abstract_;

  KnowledgeWechatArticle({
    required this.id,
    required this.title,
    required this.author,
    this.content,
    this.cover,
    this.abstract_
  });

  factory KnowledgeWechatArticle.fromJson(Map<String, dynamic> json) {
    return KnowledgeWechatArticle(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWechatArticle.id is required');
        }
        return value;
      })(),
      title: (() {
        final value = json['title']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWechatArticle.title is required');
        }
        return value;
      })(),
      author: (() {
        final value = json['author']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWechatArticle.author is required');
        }
        return value;
      })(),
      content: json['content']?.toString(),
      cover: json['cover']?.toString(),
      abstract_: json['abstract']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'title': title,
      'author': author,
      'content': content,
      'cover': cover,
      'abstract': abstract_,
    };
  }
}

class KnowledgeWechatArticlesPublishRequest {
  final List<String> accountIds;
  final List<KnowledgeWechatArticle> articles;
  final bool? sendNotification;
  final bool? groupNotification;
  final String? selectedGroupId;
  final String? scheduleTime;
  final String? idempotencyKey;

  KnowledgeWechatArticlesPublishRequest({
    required this.accountIds,
    required this.articles,
    this.sendNotification,
    this.groupNotification,
    this.selectedGroupId,
    this.scheduleTime,
    this.idempotencyKey
  });

  factory KnowledgeWechatArticlesPublishRequest.fromJson(Map<String, dynamic> json) {
    return KnowledgeWechatArticlesPublishRequest(
      accountIds: (() {
        final list = _sdkworkAsList(json['accountIds']);
        if (list == null) {
          throw FormatException('KnowledgeWechatArticlesPublishRequest.accountIds is required');
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      articles: (() {
        final list = _sdkworkAsList(json['articles']);
        if (list == null) {
          throw FormatException('KnowledgeWechatArticlesPublishRequest.articles is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeWechatArticle.fromJson(map);
      })())
            .whereType<KnowledgeWechatArticle>()
            .toList();
      })(),
      sendNotification: json['sendNotification'] is bool ? json['sendNotification'] : null,
      groupNotification: json['groupNotification'] is bool ? json['groupNotification'] : null,
      selectedGroupId: json['selectedGroupId']?.toString(),
      scheduleTime: json['scheduleTime']?.toString(),
      idempotencyKey: json['idempotencyKey']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'accountIds': accountIds.map((item) => item).toList(),
      'articles': articles.map((item) => item.toJson()).toList(),
      'sendNotification': sendNotification,
      'groupNotification': groupNotification,
      'selectedGroupId': selectedGroupId,
      'scheduleTime': scheduleTime,
      'idempotencyKey': idempotencyKey,
    };
  }
}

class KnowledgeWechatArticlesPreviewRequest {
  final String accountId;
  final List<String> wechatIds;
  final List<KnowledgeWechatArticle> articles;

  KnowledgeWechatArticlesPreviewRequest({
    required this.accountId,
    required this.wechatIds,
    required this.articles
  });

  factory KnowledgeWechatArticlesPreviewRequest.fromJson(Map<String, dynamic> json) {
    return KnowledgeWechatArticlesPreviewRequest(
      accountId: (() {
        final value = json['accountId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWechatArticlesPreviewRequest.accountId is required');
        }
        return value;
      })(),
      wechatIds: (() {
        final list = _sdkworkAsList(json['wechatIds']);
        if (list == null) {
          throw FormatException('KnowledgeWechatArticlesPreviewRequest.wechatIds is required');
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      articles: (() {
        final list = _sdkworkAsList(json['articles']);
        if (list == null) {
          throw FormatException('KnowledgeWechatArticlesPreviewRequest.articles is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeWechatArticle.fromJson(map);
      })())
            .whereType<KnowledgeWechatArticle>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'accountId': accountId,
      'wechatIds': wechatIds.map((item) => item).toList(),
      'articles': articles.map((item) => item.toJson()).toList(),
    };
  }
}

class KnowledgeWechatOperationResult {
  final bool accepted;
  final String status;
  final List<KnowledgeWechatPublishOutcome>? outcomes;

  KnowledgeWechatOperationResult({
    required this.accepted,
    required this.status,
    this.outcomes
  });

  factory KnowledgeWechatOperationResult.fromJson(Map<String, dynamic> json) {
    return KnowledgeWechatOperationResult(
      accepted: (() {
        final value = json['accepted'];
        if (value is! bool) {
          throw FormatException('KnowledgeWechatOperationResult.accepted is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWechatOperationResult.status is required');
        }
        return value;
      })(),
      outcomes: (() {
        final list = _sdkworkAsList(json['outcomes']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeWechatPublishOutcome.fromJson(map);
      })())
            .whereType<KnowledgeWechatPublishOutcome>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'accepted': accepted,
      'status': status,
      'outcomes': outcomes?.map((item) => item.toJson()).toList(),
    };
  }
}

class KnowledgeWechatPublishOutcome {
  final String accountId;
  final bool accepted;
  final String status;
  final String? publishId;
  final String? error;

  KnowledgeWechatPublishOutcome({
    required this.accountId,
    required this.accepted,
    required this.status,
    this.publishId,
    this.error
  });

  factory KnowledgeWechatPublishOutcome.fromJson(Map<String, dynamic> json) {
    return KnowledgeWechatPublishOutcome(
      accountId: (() {
        final value = json['accountId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWechatPublishOutcome.accountId is required');
        }
        return value;
      })(),
      accepted: (() {
        final value = json['accepted'];
        if (value is! bool) {
          throw FormatException('KnowledgeWechatPublishOutcome.accepted is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWechatPublishOutcome.status is required');
        }
        return value;
      })(),
      publishId: json['publishId']?.toString(),
      error: json['error']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'accountId': accountId,
      'accepted': accepted,
      'status': status,
      'publishId': publishId,
      'error': error,
    };
  }
}

class KnowledgeGitSyncRequest {
  final String spaceId;
  final String repoUrl;
  final String? branch;
  final String commitMessage;
  final String idempotencyKey;
  final String? gitAccessToken;

  KnowledgeGitSyncRequest({
    required this.spaceId,
    required this.repoUrl,
    this.branch,
    required this.commitMessage,
    required this.idempotencyKey,
    this.gitAccessToken
  });

  factory KnowledgeGitSyncRequest.fromJson(Map<String, dynamic> json) {
    return KnowledgeGitSyncRequest(
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeGitSyncRequest.spaceId is required');
        }
        return value;
      })(),
      repoUrl: (() {
        final value = json['repoUrl']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeGitSyncRequest.repoUrl is required');
        }
        return value;
      })(),
      branch: json['branch']?.toString(),
      commitMessage: (() {
        final value = json['commitMessage']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeGitSyncRequest.commitMessage is required');
        }
        return value;
      })(),
      idempotencyKey: (() {
        final value = json['idempotencyKey']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeGitSyncRequest.idempotencyKey is required');
        }
        return value;
      })(),
      gitAccessToken: json['gitAccessToken']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'spaceId': spaceId,
      'repoUrl': repoUrl,
      'branch': branch,
      'commitMessage': commitMessage,
      'idempotencyKey': idempotencyKey,
      'gitAccessToken': gitAccessToken,
    };
  }
}

class KnowledgeGitSyncResult {
  final bool accepted;
  final String status;
  final String hash;
  final int syncedCount;

  KnowledgeGitSyncResult({
    required this.accepted,
    required this.status,
    required this.hash,
    required this.syncedCount
  });

  factory KnowledgeGitSyncResult.fromJson(Map<String, dynamic> json) {
    return KnowledgeGitSyncResult(
      accepted: (() {
        final value = json['accepted'];
        if (value is! bool) {
          throw FormatException('KnowledgeGitSyncResult.accepted is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeGitSyncResult.status is required');
        }
        return value;
      })(),
      hash: (() {
        final value = json['hash']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeGitSyncResult.hash is required');
        }
        return value;
      })(),
      syncedCount: (() {
        final value = json['syncedCount'];
        if (value is! int) {
          throw FormatException('KnowledgeGitSyncResult.syncedCount is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'accepted': accepted,
      'status': status,
      'hash': hash,
      'syncedCount': syncedCount,
    };
  }
}

class KnowledgeMarketCatalogItem {
  final String id;
  final String title;
  final String icon;
  final String description;
  final String author;
  final List<String> tags;
  final int subscribersCount;
  final int documentsCount;
  final String provider;
  final String modelName;
  final bool isSubscribed;

  KnowledgeMarketCatalogItem({
    required this.id,
    required this.title,
    required this.icon,
    required this.description,
    required this.author,
    required this.tags,
    required this.subscribersCount,
    required this.documentsCount,
    required this.provider,
    required this.modelName,
    required this.isSubscribed
  });

  factory KnowledgeMarketCatalogItem.fromJson(Map<String, dynamic> json) {
    return KnowledgeMarketCatalogItem(
      id: (() {
        final value = json['id']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeMarketCatalogItem.id is required');
        }
        return value;
      })(),
      title: (() {
        final value = json['title']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeMarketCatalogItem.title is required');
        }
        return value;
      })(),
      icon: (() {
        final value = json['icon']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeMarketCatalogItem.icon is required');
        }
        return value;
      })(),
      description: (() {
        final value = json['description']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeMarketCatalogItem.description is required');
        }
        return value;
      })(),
      author: (() {
        final value = json['author']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeMarketCatalogItem.author is required');
        }
        return value;
      })(),
      tags: (() {
        final list = _sdkworkAsList(json['tags']);
        if (list == null) {
          throw FormatException('KnowledgeMarketCatalogItem.tags is required');
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      subscribersCount: (() {
        final value = json['subscribersCount'];
        if (value is! int) {
          throw FormatException('KnowledgeMarketCatalogItem.subscribersCount is required');
        }
        return value;
      })(),
      documentsCount: (() {
        final value = json['documentsCount'];
        if (value is! int) {
          throw FormatException('KnowledgeMarketCatalogItem.documentsCount is required');
        }
        return value;
      })(),
      provider: (() {
        final value = json['provider']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeMarketCatalogItem.provider is required');
        }
        return value;
      })(),
      modelName: (() {
        final value = json['modelName']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeMarketCatalogItem.modelName is required');
        }
        return value;
      })(),
      isSubscribed: (() {
        final value = json['isSubscribed'];
        if (value is! bool) {
          throw FormatException('KnowledgeMarketCatalogItem.isSubscribed is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'id': id,
      'title': title,
      'icon': icon,
      'description': description,
      'author': author,
      'tags': tags.map((item) => item).toList(),
      'subscribersCount': subscribersCount,
      'documentsCount': documentsCount,
      'provider': provider,
      'modelName': modelName,
      'isSubscribed': isSubscribed,
    };
  }
}

class KnowledgeMarketSubscriptionRequest {
  final String listingId;

  KnowledgeMarketSubscriptionRequest({
    required this.listingId
  });

  factory KnowledgeMarketSubscriptionRequest.fromJson(Map<String, dynamic> json) {
    return KnowledgeMarketSubscriptionRequest(
      listingId: (() {
        final value = json['listingId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeMarketSubscriptionRequest.listingId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'listingId': listingId,
    };
  }
}

class KnowledgeMarketSubscriptionResult {
  final bool accepted;
  final String status;

  KnowledgeMarketSubscriptionResult({
    required this.accepted,
    required this.status
  });

  factory KnowledgeMarketSubscriptionResult.fromJson(Map<String, dynamic> json) {
    return KnowledgeMarketSubscriptionResult(
      accepted: (() {
        final value = json['accepted'];
        if (value is! bool) {
          throw FormatException('KnowledgeMarketSubscriptionResult.accepted is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeMarketSubscriptionResult.status is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'accepted': accepted,
      'status': status,
    };
  }
}

class KnowledgeMediaTaskRequest {
  final String spaceId;
  final String taskType;
  final String? prompt;
  final String? aspectMode;
  final String? styleMode;
  final String? sourceUrl;
  final String? documentId;

  KnowledgeMediaTaskRequest({
    required this.spaceId,
    required this.taskType,
    this.prompt,
    this.aspectMode,
    this.styleMode,
    this.sourceUrl,
    this.documentId
  });

  factory KnowledgeMediaTaskRequest.fromJson(Map<String, dynamic> json) {
    return KnowledgeMediaTaskRequest(
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeMediaTaskRequest.spaceId is required');
        }
        return value;
      })(),
      taskType: (() {
        final value = json['taskType']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeMediaTaskRequest.taskType is required');
        }
        return value;
      })(),
      prompt: json['prompt']?.toString(),
      aspectMode: json['aspectMode']?.toString(),
      styleMode: json['styleMode']?.toString(),
      sourceUrl: json['sourceUrl']?.toString(),
      documentId: json['documentId']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'spaceId': spaceId,
      'taskType': taskType,
      'prompt': prompt,
      'aspectMode': aspectMode,
      'styleMode': styleMode,
      'sourceUrl': sourceUrl,
      'documentId': documentId,
    };
  }
}

class KnowledgeMediaTaskResult {
  final bool accepted;
  final String status;
  final String? url;
  final String? resolution;
  final String? text;
  final List<String> suggestions;
  final List<String> similars;

  KnowledgeMediaTaskResult({
    required this.accepted,
    required this.status,
    this.url,
    this.resolution,
    this.text,
    required this.suggestions,
    required this.similars
  });

  factory KnowledgeMediaTaskResult.fromJson(Map<String, dynamic> json) {
    return KnowledgeMediaTaskResult(
      accepted: (() {
        final value = json['accepted'];
        if (value is! bool) {
          throw FormatException('KnowledgeMediaTaskResult.accepted is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeMediaTaskResult.status is required');
        }
        return value;
      })(),
      url: json['url']?.toString(),
      resolution: json['resolution']?.toString(),
      text: json['text']?.toString(),
      suggestions: (() {
        final list = _sdkworkAsList(json['suggestions']);
        if (list == null) {
          throw FormatException('KnowledgeMediaTaskResult.suggestions is required');
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })(),
      similars: (() {
        final list = _sdkworkAsList(json['similars']);
        if (list == null) {
          throw FormatException('KnowledgeMediaTaskResult.similars is required');
        }
        return list
            .map((item) => item?.toString())
            .whereType<String>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'accepted': accepted,
      'status': status,
      'url': url,
      'resolution': resolution,
      'text': text,
      'suggestions': suggestions.map((item) => item).toList(),
      'similars': similars.map((item) => item).toList(),
    };
  }
}

class ConsumeGroupKnowledgebaseLaunchTicketRequest {
  final String ticket;

  ConsumeGroupKnowledgebaseLaunchTicketRequest({
    required this.ticket
  });

  factory ConsumeGroupKnowledgebaseLaunchTicketRequest.fromJson(Map<String, dynamic> json) {
    return ConsumeGroupKnowledgebaseLaunchTicketRequest(
      ticket: (() {
        final value = json['ticket']?.toString();
        if (value == null) {
          throw FormatException('ConsumeGroupKnowledgebaseLaunchTicketRequest.ticket is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'ticket': ticket,
    };
  }
}

class GroupKnowledgebaseLaunchTarget {
  final String conversationId;
  final String spaceId;
  final String spaceUuid;
  final String groupName;
  final String lifecycleState;

  GroupKnowledgebaseLaunchTarget({
    required this.conversationId,
    required this.spaceId,
    required this.spaceUuid,
    required this.groupName,
    required this.lifecycleState
  });

  factory GroupKnowledgebaseLaunchTarget.fromJson(Map<String, dynamic> json) {
    return GroupKnowledgebaseLaunchTarget(
      conversationId: (() {
        final value = json['conversationId']?.toString();
        if (value == null) {
          throw FormatException('GroupKnowledgebaseLaunchTarget.conversationId is required');
        }
        return value;
      })(),
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('GroupKnowledgebaseLaunchTarget.spaceId is required');
        }
        return value;
      })(),
      spaceUuid: (() {
        final value = json['spaceUuid']?.toString();
        if (value == null) {
          throw FormatException('GroupKnowledgebaseLaunchTarget.spaceUuid is required');
        }
        return value;
      })(),
      groupName: (() {
        final value = json['groupName']?.toString();
        if (value == null) {
          throw FormatException('GroupKnowledgebaseLaunchTarget.groupName is required');
        }
        return value;
      })(),
      lifecycleState: (() {
        final value = json['lifecycleState']?.toString();
        if (value == null) {
          throw FormatException('GroupKnowledgebaseLaunchTarget.lifecycleState is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'conversationId': conversationId,
      'spaceId': spaceId,
      'spaceUuid': spaceUuid,
      'groupName': groupName,
      'lifecycleState': lifecycleState,
    };
  }
}

class SdkWorkApiResponse {
  final int code;
  final dynamic data;
  final String traceId;

  SdkWorkApiResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory SdkWorkApiResponse.fromJson(Map<String, dynamic> json) {
    return SdkWorkApiResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('SdkWorkApiResponse.code is required');
        }
        return value;
      })(),
      data: json['data'],
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('SdkWorkApiResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class SdkWorkCommandData {
  final bool accepted;
  final String? resourceId;
  final String? status;

  SdkWorkCommandData({
    required this.accepted,
    this.resourceId,
    this.status
  });

  factory SdkWorkCommandData.fromJson(Map<String, dynamic> json) {
    return SdkWorkCommandData(
      accepted: (() {
        final value = json['accepted'];
        if (value is! bool) {
          throw FormatException('SdkWorkCommandData.accepted is required');
        }
        return value;
      })(),
      resourceId: json['resourceId']?.toString(),
      status: json['status']?.toString()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'accepted': accepted,
      'resourceId': resourceId,
      'status': status,
    };
  }
}

class PageInfo {
  final String mode;
  final int? page;
  final int? pageSize;
  final String? totalItems;
  final int? totalPages;
  final String? nextCursor;
  final bool? hasMore;

  PageInfo({
    required this.mode,
    this.page,
    this.pageSize,
    this.totalItems,
    this.totalPages,
    this.nextCursor,
    this.hasMore
  });

  factory PageInfo.fromJson(Map<String, dynamic> json) {
    return PageInfo(
      mode: (() {
        final value = json['mode']?.toString();
        if (value == null) {
          throw FormatException('PageInfo.mode is required');
        }
        return value;
      })(),
      page: json['page'] is int ? json['page'] : null,
      pageSize: json['pageSize'] is int ? json['pageSize'] : null,
      totalItems: json['totalItems']?.toString(),
      totalPages: json['totalPages'] is int ? json['totalPages'] : null,
      nextCursor: json['nextCursor']?.toString(),
      hasMore: json['hasMore'] is bool ? json['hasMore'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'mode': mode,
      'page': page,
      'pageSize': pageSize,
      'totalItems': totalItems,
      'totalPages': totalPages,
      'nextCursor': nextCursor,
      'hasMore': hasMore,
    };
  }
}

class ProblemDetail {
  final String type;
  final String title;
  final int status;
  final String? detail;
  final String? instance;
  final int code;
  final String traceId;
  final List<FieldError>? errors;

  ProblemDetail({
    required this.type,
    required this.title,
    required this.status,
    this.detail,
    this.instance,
    required this.code,
    required this.traceId,
    this.errors
  });

  factory ProblemDetail.fromJson(Map<String, dynamic> json) {
    return ProblemDetail(
      type: (() {
        final value = json['type']?.toString();
        if (value == null) {
          throw FormatException('ProblemDetail.type is required');
        }
        return value;
      })(),
      title: (() {
        final value = json['title']?.toString();
        if (value == null) {
          throw FormatException('ProblemDetail.title is required');
        }
        return value;
      })(),
      status: (() {
        final value = json['status'];
        if (value is! int) {
          throw FormatException('ProblemDetail.status is required');
        }
        return value;
      })(),
      detail: json['detail']?.toString(),
      instance: json['instance']?.toString(),
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ProblemDetail.code is required');
        }
        return value;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ProblemDetail.traceId is required');
        }
        return value;
      })(),
      errors: (() {
        final list = _sdkworkAsList(json['errors']);
        if (list == null) {
          return null;
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : FieldError.fromJson(map);
      })())
            .whereType<FieldError>()
            .toList();
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'type': type,
      'title': title,
      'status': status,
      'detail': detail,
      'instance': instance,
      'code': code,
      'traceId': traceId,
      'errors': errors?.map((item) => item.toJson()).toList(),
    };
  }
}

class FieldError {
  final String field;
  final String message;
  final int? code;

  FieldError({
    required this.field,
    required this.message,
    this.code
  });

  factory FieldError.fromJson(Map<String, dynamic> json) {
    return FieldError(
      field: (() {
        final value = json['field']?.toString();
        if (value == null) {
          throw FormatException('FieldError.field is required');
        }
        return value;
      })(),
      message: (() {
        final value = json['message']?.toString();
        if (value == null) {
          throw FormatException('FieldError.message is required');
        }
        return value;
      })(),
      code: json['code'] is int ? json['code'] : null
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'field': field,
      'message': message,
      'code': code,
    };
  }
}

class KnowledgeBrowserListData {
  final String spaceId;
  final String driveSpaceId;
  final String? parentId;
  final String view;
  final int pageSize;
  final List<KnowledgeBrowserNode> items;
  final PageInfo pageInfo;

  KnowledgeBrowserListData({
    required this.spaceId,
    required this.driveSpaceId,
    this.parentId,
    required this.view,
    required this.pageSize,
    required this.items,
    required this.pageInfo
  });

  factory KnowledgeBrowserListData.fromJson(Map<String, dynamic> json) {
    return KnowledgeBrowserListData(
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeBrowserListData.spaceId is required');
        }
        return value;
      })(),
      driveSpaceId: (() {
        final value = json['driveSpaceId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeBrowserListData.driveSpaceId is required');
        }
        return value;
      })(),
      parentId: json['parentId']?.toString(),
      view: (() {
        final value = json['view']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeBrowserListData.view is required');
        }
        return value;
      })(),
      pageSize: (() {
        final value = json['pageSize'];
        if (value is! int) {
          throw FormatException('KnowledgeBrowserListData.pageSize is required');
        }
        return value;
      })(),
      items: (() {
        final list = _sdkworkAsList(json['items']);
        if (list == null) {
          throw FormatException('KnowledgeBrowserListData.items is required');
        }
        return list
            .map((item) => (() {
        final map = _sdkworkAsMap(item);
        return map == null ? null : KnowledgeBrowserNode.fromJson(map);
      })())
            .whereType<KnowledgeBrowserNode>()
            .toList();
      })(),
      pageInfo: (() {
        final map = _sdkworkAsMap(json['pageInfo']);
        if (map == null) {
          throw FormatException('KnowledgeBrowserListData.pageInfo is required');
        }
        return PageInfo.fromJson(map);
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'spaceId': spaceId,
      'driveSpaceId': driveSpaceId,
      'parentId': parentId,
      'view': view,
      'pageSize': pageSize,
      'items': items.map((item) => item.toJson()).toList(),
      'pageInfo': pageInfo.toJson(),
    };
  }
}

class KnowledgeWikiPublication {
  final String uuid;
  final String spaceId;
  final String driveSpaceUuid;
  final String? sourceRootNodeUuid;
  final String status;
  final String title;
  final String homepageSourcePath;
  final String publicationMode;
  final String defaultVisibility;
  final String updatePolicy;
  final String providerGeneration;
  final String navigationGeneration;
  final String searchGeneration;
  final String lastProjectedDriveCheckpoint;
  final String version;

  KnowledgeWikiPublication({
    required this.uuid,
    required this.spaceId,
    required this.driveSpaceUuid,
    required this.sourceRootNodeUuid,
    required this.status,
    required this.title,
    required this.homepageSourcePath,
    required this.publicationMode,
    required this.defaultVisibility,
    required this.updatePolicy,
    required this.providerGeneration,
    required this.navigationGeneration,
    required this.searchGeneration,
    required this.lastProjectedDriveCheckpoint,
    required this.version
  });

  factory KnowledgeWikiPublication.fromJson(Map<String, dynamic> json) {
    return KnowledgeWikiPublication(
      uuid: (() {
        final value = json['uuid']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiPublication.uuid is required');
        }
        return value;
      })(),
      spaceId: (() {
        final value = json['spaceId']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiPublication.spaceId is required');
        }
        return value;
      })(),
      driveSpaceUuid: (() {
        final value = json['driveSpaceUuid']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiPublication.driveSpaceUuid is required');
        }
        return value;
      })(),
      sourceRootNodeUuid: (() {
        if (!json.containsKey('sourceRootNodeUuid')) {
          throw FormatException('KnowledgeWikiPublication.sourceRootNodeUuid is required');
        }
        final _sdkworkRequiredValue = json['sourceRootNodeUuid'];
        if (_sdkworkRequiredValue == null) {
          return null;
        }
        return (() {
        final value = _sdkworkRequiredValue?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiPublication.sourceRootNodeUuid is required');
        }
        return value;
      })();
      })(),
      status: (() {
        final value = json['status']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiPublication.status is required');
        }
        return value;
      })(),
      title: (() {
        final value = json['title']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiPublication.title is required');
        }
        return value;
      })(),
      homepageSourcePath: (() {
        final value = json['homepageSourcePath']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiPublication.homepageSourcePath is required');
        }
        return value;
      })(),
      publicationMode: (() {
        final value = json['publicationMode']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiPublication.publicationMode is required');
        }
        return value;
      })(),
      defaultVisibility: (() {
        final value = json['defaultVisibility']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiPublication.defaultVisibility is required');
        }
        return value;
      })(),
      updatePolicy: (() {
        final value = json['updatePolicy']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiPublication.updatePolicy is required');
        }
        return value;
      })(),
      providerGeneration: (() {
        final value = json['providerGeneration']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiPublication.providerGeneration is required');
        }
        return value;
      })(),
      navigationGeneration: (() {
        final value = json['navigationGeneration']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiPublication.navigationGeneration is required');
        }
        return value;
      })(),
      searchGeneration: (() {
        final value = json['searchGeneration']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiPublication.searchGeneration is required');
        }
        return value;
      })(),
      lastProjectedDriveCheckpoint: (() {
        final value = json['lastProjectedDriveCheckpoint']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiPublication.lastProjectedDriveCheckpoint is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiPublication.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'uuid': uuid,
      'spaceId': spaceId,
      'driveSpaceUuid': driveSpaceUuid,
      'sourceRootNodeUuid': sourceRootNodeUuid,
      'status': status,
      'title': title,
      'homepageSourcePath': homepageSourcePath,
      'publicationMode': publicationMode,
      'defaultVisibility': defaultVisibility,
      'updatePolicy': updatePolicy,
      'providerGeneration': providerGeneration,
      'navigationGeneration': navigationGeneration,
      'searchGeneration': searchGeneration,
      'lastProjectedDriveCheckpoint': lastProjectedDriveCheckpoint,
      'version': version,
    };
  }
}

class KnowledgeWikiSourceFile {
  final String uuid;
  final String driveNodeUuid;
  final String driveVersionUuid;
  final String sourcePath;
  final String? canonicalRoute;
  final String fileKind;
  final String mediaType;
  final String sizeBytes;
  final String contentSha256;
  final String sourceState;
  final String publicationState;
  final String visibility;
  final String indexState;
  final String? publicDriveVersionUuid;
  final String pagePublicVersion;
  final String version;

  KnowledgeWikiSourceFile({
    required this.uuid,
    required this.driveNodeUuid,
    required this.driveVersionUuid,
    required this.sourcePath,
    required this.canonicalRoute,
    required this.fileKind,
    required this.mediaType,
    required this.sizeBytes,
    required this.contentSha256,
    required this.sourceState,
    required this.publicationState,
    required this.visibility,
    required this.indexState,
    required this.publicDriveVersionUuid,
    required this.pagePublicVersion,
    required this.version
  });

  factory KnowledgeWikiSourceFile.fromJson(Map<String, dynamic> json) {
    return KnowledgeWikiSourceFile(
      uuid: (() {
        final value = json['uuid']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiSourceFile.uuid is required');
        }
        return value;
      })(),
      driveNodeUuid: (() {
        final value = json['driveNodeUuid']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiSourceFile.driveNodeUuid is required');
        }
        return value;
      })(),
      driveVersionUuid: (() {
        final value = json['driveVersionUuid']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiSourceFile.driveVersionUuid is required');
        }
        return value;
      })(),
      sourcePath: (() {
        final value = json['sourcePath']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiSourceFile.sourcePath is required');
        }
        return value;
      })(),
      canonicalRoute: (() {
        if (!json.containsKey('canonicalRoute')) {
          throw FormatException('KnowledgeWikiSourceFile.canonicalRoute is required');
        }
        final _sdkworkRequiredValue = json['canonicalRoute'];
        if (_sdkworkRequiredValue == null) {
          return null;
        }
        return (() {
        final value = _sdkworkRequiredValue?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiSourceFile.canonicalRoute is required');
        }
        return value;
      })();
      })(),
      fileKind: (() {
        final value = json['fileKind']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiSourceFile.fileKind is required');
        }
        return value;
      })(),
      mediaType: (() {
        final value = json['mediaType']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiSourceFile.mediaType is required');
        }
        return value;
      })(),
      sizeBytes: (() {
        final value = json['sizeBytes']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiSourceFile.sizeBytes is required');
        }
        return value;
      })(),
      contentSha256: (() {
        final value = json['contentSha256']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiSourceFile.contentSha256 is required');
        }
        return value;
      })(),
      sourceState: (() {
        final value = json['sourceState']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiSourceFile.sourceState is required');
        }
        return value;
      })(),
      publicationState: (() {
        final value = json['publicationState']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiSourceFile.publicationState is required');
        }
        return value;
      })(),
      visibility: (() {
        final value = json['visibility']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiSourceFile.visibility is required');
        }
        return value;
      })(),
      indexState: (() {
        final value = json['indexState']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiSourceFile.indexState is required');
        }
        return value;
      })(),
      publicDriveVersionUuid: (() {
        if (!json.containsKey('publicDriveVersionUuid')) {
          throw FormatException('KnowledgeWikiSourceFile.publicDriveVersionUuid is required');
        }
        final _sdkworkRequiredValue = json['publicDriveVersionUuid'];
        if (_sdkworkRequiredValue == null) {
          return null;
        }
        return (() {
        final value = _sdkworkRequiredValue?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiSourceFile.publicDriveVersionUuid is required');
        }
        return value;
      })();
      })(),
      pagePublicVersion: (() {
        final value = json['pagePublicVersion']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiSourceFile.pagePublicVersion is required');
        }
        return value;
      })(),
      version: (() {
        final value = json['version']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiSourceFile.version is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'uuid': uuid,
      'driveNodeUuid': driveNodeUuid,
      'driveVersionUuid': driveVersionUuid,
      'sourcePath': sourcePath,
      'canonicalRoute': canonicalRoute,
      'fileKind': fileKind,
      'mediaType': mediaType,
      'sizeBytes': sizeBytes,
      'contentSha256': contentSha256,
      'sourceState': sourceState,
      'publicationState': publicationState,
      'visibility': visibility,
      'indexState': indexState,
      'publicDriveVersionUuid': publicDriveVersionUuid,
      'pagePublicVersion': pagePublicVersion,
      'version': version,
    };
  }
}

class KnowledgeWikiPublicationVersionCommandRequest {
  final String expectedVersion;

  KnowledgeWikiPublicationVersionCommandRequest({
    required this.expectedVersion
  });

  factory KnowledgeWikiPublicationVersionCommandRequest.fromJson(Map<String, dynamic> json) {
    return KnowledgeWikiPublicationVersionCommandRequest(
      expectedVersion: (() {
        final value = json['expectedVersion']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiPublicationVersionCommandRequest.expectedVersion is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'expectedVersion': expectedVersion,
    };
  }
}

class PublishKnowledgeWikiSourceFileRequest {
  final String visibility;
  final String expectedPublicationVersion;
  final String expectedPageVersion;

  PublishKnowledgeWikiSourceFileRequest({
    required this.visibility,
    required this.expectedPublicationVersion,
    required this.expectedPageVersion
  });

  factory PublishKnowledgeWikiSourceFileRequest.fromJson(Map<String, dynamic> json) {
    return PublishKnowledgeWikiSourceFileRequest(
      visibility: (() {
        final value = json['visibility']?.toString();
        if (value == null) {
          throw FormatException('PublishKnowledgeWikiSourceFileRequest.visibility is required');
        }
        return value;
      })(),
      expectedPublicationVersion: (() {
        final value = json['expectedPublicationVersion']?.toString();
        if (value == null) {
          throw FormatException('PublishKnowledgeWikiSourceFileRequest.expectedPublicationVersion is required');
        }
        return value;
      })(),
      expectedPageVersion: (() {
        final value = json['expectedPageVersion']?.toString();
        if (value == null) {
          throw FormatException('PublishKnowledgeWikiSourceFileRequest.expectedPageVersion is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'visibility': visibility,
      'expectedPublicationVersion': expectedPublicationVersion,
      'expectedPageVersion': expectedPageVersion,
    };
  }
}

class KnowledgeWikiSourceFileVersionCommandRequest {
  final String expectedPublicationVersion;
  final String expectedPageVersion;

  KnowledgeWikiSourceFileVersionCommandRequest({
    required this.expectedPublicationVersion,
    required this.expectedPageVersion
  });

  factory KnowledgeWikiSourceFileVersionCommandRequest.fromJson(Map<String, dynamic> json) {
    return KnowledgeWikiSourceFileVersionCommandRequest(
      expectedPublicationVersion: (() {
        final value = json['expectedPublicationVersion']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiSourceFileVersionCommandRequest.expectedPublicationVersion is required');
        }
        return value;
      })(),
      expectedPageVersion: (() {
        final value = json['expectedPageVersion']?.toString();
        if (value == null) {
          throw FormatException('KnowledgeWikiSourceFileVersionCommandRequest.expectedPageVersion is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'expectedPublicationVersion': expectedPublicationVersion,
      'expectedPageVersion': expectedPageVersion,
    };
  }
}

class ChangeKnowledgeWikiSourceFileVisibilityRequest {
  final String visibility;
  final String expectedPublicationVersion;
  final String expectedPageVersion;

  ChangeKnowledgeWikiSourceFileVisibilityRequest({
    required this.visibility,
    required this.expectedPublicationVersion,
    required this.expectedPageVersion
  });

  factory ChangeKnowledgeWikiSourceFileVisibilityRequest.fromJson(Map<String, dynamic> json) {
    return ChangeKnowledgeWikiSourceFileVisibilityRequest(
      visibility: (() {
        final value = json['visibility']?.toString();
        if (value == null) {
          throw FormatException('ChangeKnowledgeWikiSourceFileVisibilityRequest.visibility is required');
        }
        return value;
      })(),
      expectedPublicationVersion: (() {
        final value = json['expectedPublicationVersion']?.toString();
        if (value == null) {
          throw FormatException('ChangeKnowledgeWikiSourceFileVisibilityRequest.expectedPublicationVersion is required');
        }
        return value;
      })(),
      expectedPageVersion: (() {
        final value = json['expectedPageVersion']?.toString();
        if (value == null) {
          throw FormatException('ChangeKnowledgeWikiSourceFileVisibilityRequest.expectedPageVersion is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'visibility': visibility,
      'expectedPublicationVersion': expectedPublicationVersion,
      'expectedPageVersion': expectedPageVersion,
    };
  }
}

class KnowledgeWikiSourceFileCommandResult {
  final KnowledgeWikiPublication publication;
  final KnowledgeWikiSourceFile sourceFile;

  KnowledgeWikiSourceFileCommandResult({
    required this.publication,
    required this.sourceFile
  });

  factory KnowledgeWikiSourceFileCommandResult.fromJson(Map<String, dynamic> json) {
    return KnowledgeWikiSourceFileCommandResult(
      publication: (() {
        final map = _sdkworkAsMap(json['publication']);
        if (map == null) {
          throw FormatException('KnowledgeWikiSourceFileCommandResult.publication is required');
        }
        return KnowledgeWikiPublication.fromJson(map);
      })(),
      sourceFile: (() {
        final map = _sdkworkAsMap(json['sourceFile']);
        if (map == null) {
          throw FormatException('KnowledgeWikiSourceFileCommandResult.sourceFile is required');
        }
        return KnowledgeWikiSourceFile.fromJson(map);
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'publication': publication.toJson(),
      'sourceFile': sourceFile.toJson(),
    };
  }
}

class GroupLaunchesConsumeResponse {
  final int code;
  final dynamic data;
  final String traceId;

  GroupLaunchesConsumeResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory GroupLaunchesConsumeResponse.fromJson(Map<String, dynamic> json) {
    return GroupLaunchesConsumeResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('GroupLaunchesConsumeResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('GroupLaunchesConsumeResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('GroupLaunchesConsumeResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class SpacesCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  SpacesCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory SpacesCreateResponse201.fromJson(Map<String, dynamic> json) {
    return SpacesCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('SpacesCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('SpacesCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('SpacesCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class SpacesRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  SpacesRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory SpacesRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return SpacesRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('SpacesRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('SpacesRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('SpacesRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class SpacesUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  SpacesUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory SpacesUpdateResponse.fromJson(Map<String, dynamic> json) {
    return SpacesUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('SpacesUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('SpacesUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('SpacesUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DriveImportsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  DriveImportsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DriveImportsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return DriveImportsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DriveImportsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DriveImportsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DriveImportsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class GitImportsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  GitImportsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory GitImportsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return GitImportsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('GitImportsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('GitImportsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('GitImportsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class IngestsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  IngestsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory IngestsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return IngestsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('IngestsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('IngestsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('IngestsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class IngestsRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  IngestsRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory IngestsRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return IngestsRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('IngestsRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('IngestsRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('IngestsRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DocumentsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DocumentsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DocumentsListResponse.fromJson(Map<String, dynamic> json) {
    return DocumentsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DocumentsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DocumentsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DocumentsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DocumentsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  DocumentsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DocumentsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return DocumentsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DocumentsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DocumentsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DocumentsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DocumentsRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DocumentsRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DocumentsRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return DocumentsRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DocumentsRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DocumentsRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DocumentsRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DocumentsUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DocumentsUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DocumentsUpdateResponse.fromJson(Map<String, dynamic> json) {
    return DocumentsUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DocumentsUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DocumentsUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DocumentsUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DocumentsContentListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DocumentsContentListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DocumentsContentListResponse.fromJson(Map<String, dynamic> json) {
    return DocumentsContentListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DocumentsContentListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DocumentsContentListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DocumentsContentListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DocumentsVersionsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  DocumentsVersionsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DocumentsVersionsListResponse.fromJson(Map<String, dynamic> json) {
    return DocumentsVersionsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DocumentsVersionsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DocumentsVersionsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DocumentsVersionsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class DocumentsVersionsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  DocumentsVersionsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory DocumentsVersionsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return DocumentsVersionsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('DocumentsVersionsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('DocumentsVersionsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('DocumentsVersionsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class OkfConceptsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  OkfConceptsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory OkfConceptsListResponse.fromJson(Map<String, dynamic> json) {
    return OkfConceptsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('OkfConceptsListResponse.code is required');
        }
        return value;
      })(),
      data: json['data'],
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('OkfConceptsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class OkfConceptsRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  OkfConceptsRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory OkfConceptsRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return OkfConceptsRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('OkfConceptsRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('OkfConceptsRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('OkfConceptsRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class OkfConceptsRevisionsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  OkfConceptsRevisionsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory OkfConceptsRevisionsListResponse.fromJson(Map<String, dynamic> json) {
    return OkfConceptsRevisionsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('OkfConceptsRevisionsListResponse.code is required');
        }
        return value;
      })(),
      data: json['data'],
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('OkfConceptsRevisionsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class OkfBundleIndexRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  OkfBundleIndexRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory OkfBundleIndexRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return OkfBundleIndexRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('OkfBundleIndexRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('OkfBundleIndexRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('OkfBundleIndexRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class OkfBundleLogRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  OkfBundleLogRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory OkfBundleLogRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return OkfBundleLogRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('OkfBundleLogRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('OkfBundleLogRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('OkfBundleLogRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class OkfBundleProfileRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  OkfBundleProfileRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory OkfBundleProfileRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return OkfBundleProfileRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('OkfBundleProfileRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('OkfBundleProfileRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('OkfBundleProfileRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class OkfQueriesCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  OkfQueriesCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory OkfQueriesCreateResponse201.fromJson(Map<String, dynamic> json) {
    return OkfQueriesCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('OkfQueriesCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('OkfQueriesCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('OkfQueriesCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class OkfQueriesFileAnswerResponse {
  final int code;
  final dynamic data;
  final String traceId;

  OkfQueriesFileAnswerResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory OkfQueriesFileAnswerResponse.fromJson(Map<String, dynamic> json) {
    return OkfQueriesFileAnswerResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('OkfQueriesFileAnswerResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('OkfQueriesFileAnswerResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('OkfQueriesFileAnswerResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class OkfContextPacksCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  OkfContextPacksCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory OkfContextPacksCreateResponse201.fromJson(Map<String, dynamic> json) {
    return OkfContextPacksCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('OkfContextPacksCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('OkfContextPacksCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('OkfContextPacksCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class SpacesBrowserListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  SpacesBrowserListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory SpacesBrowserListResponse.fromJson(Map<String, dynamic> json) {
    return SpacesBrowserListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('SpacesBrowserListResponse.code is required');
        }
        return value;
      })(),
      data: json['data'],
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('SpacesBrowserListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class RetrievalsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  RetrievalsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory RetrievalsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return RetrievalsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('RetrievalsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('RetrievalsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('RetrievalsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class RetrievalsRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  RetrievalsRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory RetrievalsRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return RetrievalsRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('RetrievalsRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('RetrievalsRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('RetrievalsRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ContextPacksCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  ContextPacksCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ContextPacksCreateResponse201.fromJson(Map<String, dynamic> json) {
    return ContextPacksCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ContextPacksCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ContextPacksCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ContextPacksCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AgentProfilesCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  AgentProfilesCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AgentProfilesCreateResponse201.fromJson(Map<String, dynamic> json) {
    return AgentProfilesCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AgentProfilesCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AgentProfilesCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AgentProfilesCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AgentProfilesRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AgentProfilesRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AgentProfilesRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return AgentProfilesRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AgentProfilesRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AgentProfilesRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AgentProfilesRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AgentProfilesUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AgentProfilesUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AgentProfilesUpdateResponse.fromJson(Map<String, dynamic> json) {
    return AgentProfilesUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AgentProfilesUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AgentProfilesUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AgentProfilesUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AgentProfilesBindingsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AgentProfilesBindingsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AgentProfilesBindingsListResponse.fromJson(Map<String, dynamic> json) {
    return AgentProfilesBindingsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AgentProfilesBindingsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AgentProfilesBindingsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AgentProfilesBindingsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AgentProfilesBindingsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  AgentProfilesBindingsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AgentProfilesBindingsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return AgentProfilesBindingsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AgentProfilesBindingsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AgentProfilesBindingsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AgentProfilesBindingsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AgentProfilesBindingsUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  AgentProfilesBindingsUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AgentProfilesBindingsUpdateResponse.fromJson(Map<String, dynamic> json) {
    return AgentProfilesBindingsUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AgentProfilesBindingsUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AgentProfilesBindingsUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AgentProfilesBindingsUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AgentProfilesRetrievalPreviewCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  AgentProfilesRetrievalPreviewCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AgentProfilesRetrievalPreviewCreateResponse201.fromJson(Map<String, dynamic> json) {
    return AgentProfilesRetrievalPreviewCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AgentProfilesRetrievalPreviewCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AgentProfilesRetrievalPreviewCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AgentProfilesRetrievalPreviewCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class AgentProfilesChatCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  AgentProfilesChatCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory AgentProfilesChatCreateResponse201.fromJson(Map<String, dynamic> json) {
    return AgentProfilesChatCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('AgentProfilesChatCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('AgentProfilesChatCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('AgentProfilesChatCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class SpacesContextBindingsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  SpacesContextBindingsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory SpacesContextBindingsListResponse.fromJson(Map<String, dynamic> json) {
    return SpacesContextBindingsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('SpacesContextBindingsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('SpacesContextBindingsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('SpacesContextBindingsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class SpacesContextBindingsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  SpacesContextBindingsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory SpacesContextBindingsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return SpacesContextBindingsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('SpacesContextBindingsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('SpacesContextBindingsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('SpacesContextBindingsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class SpacesMembersListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  SpacesMembersListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory SpacesMembersListResponse.fromJson(Map<String, dynamic> json) {
    return SpacesMembersListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('SpacesMembersListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('SpacesMembersListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('SpacesMembersListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class SpacesMembersCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  SpacesMembersCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory SpacesMembersCreateResponse201.fromJson(Map<String, dynamic> json) {
    return SpacesMembersCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('SpacesMembersCreateResponse201.code is required');
        }
        return value;
      })(),
      data: json['data'],
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('SpacesMembersCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ContextBindingsRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  ContextBindingsRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ContextBindingsRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return ContextBindingsRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ContextBindingsRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ContextBindingsRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ContextBindingsRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class ContextBindingsUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  ContextBindingsUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory ContextBindingsUpdateResponse.fromJson(Map<String, dynamic> json) {
    return ContextBindingsUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('ContextBindingsUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('ContextBindingsUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('ContextBindingsUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class OkfConceptsUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  OkfConceptsUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory OkfConceptsUpdateResponse.fromJson(Map<String, dynamic> json) {
    return OkfConceptsUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('OkfConceptsUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('OkfConceptsUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('OkfConceptsUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class OkfBundleExportCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  OkfBundleExportCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory OkfBundleExportCreateResponse201.fromJson(Map<String, dynamic> json) {
    return OkfBundleExportCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('OkfBundleExportCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('OkfBundleExportCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('OkfBundleExportCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class OkfBundleExportRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  OkfBundleExportRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory OkfBundleExportRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return OkfBundleExportRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('OkfBundleExportRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('OkfBundleExportRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('OkfBundleExportRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class OkfBundleImportCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  OkfBundleImportCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory OkfBundleImportCreateResponse201.fromJson(Map<String, dynamic> json) {
    return OkfBundleImportCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('OkfBundleImportCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('OkfBundleImportCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('OkfBundleImportCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class OkfLintRunsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  OkfLintRunsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory OkfLintRunsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return OkfLintRunsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('OkfLintRunsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('OkfLintRunsCreateResponse201.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('OkfLintRunsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class WechatOfficialAccountsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  WechatOfficialAccountsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory WechatOfficialAccountsListResponse.fromJson(Map<String, dynamic> json) {
    return WechatOfficialAccountsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('WechatOfficialAccountsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('WechatOfficialAccountsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('WechatOfficialAccountsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class WechatOfficialAccountsUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  WechatOfficialAccountsUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory WechatOfficialAccountsUpdateResponse.fromJson(Map<String, dynamic> json) {
    return WechatOfficialAccountsUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('WechatOfficialAccountsUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('WechatOfficialAccountsUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('WechatOfficialAccountsUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class WechatOfficialAccountsFanTagsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  WechatOfficialAccountsFanTagsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory WechatOfficialAccountsFanTagsListResponse.fromJson(Map<String, dynamic> json) {
    return WechatOfficialAccountsFanTagsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('WechatOfficialAccountsFanTagsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('WechatOfficialAccountsFanTagsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('WechatOfficialAccountsFanTagsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class WechatAppletsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  WechatAppletsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory WechatAppletsListResponse.fromJson(Map<String, dynamic> json) {
    return WechatAppletsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('WechatAppletsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('WechatAppletsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('WechatAppletsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class WechatAppletsUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  WechatAppletsUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory WechatAppletsUpdateResponse.fromJson(Map<String, dynamic> json) {
    return WechatAppletsUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('WechatAppletsUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('WechatAppletsUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('WechatAppletsUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class WechatArticlesPublishResponse {
  final int code;
  final dynamic data;
  final String traceId;

  WechatArticlesPublishResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory WechatArticlesPublishResponse.fromJson(Map<String, dynamic> json) {
    return WechatArticlesPublishResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('WechatArticlesPublishResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('WechatArticlesPublishResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('WechatArticlesPublishResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class WechatArticlesPreviewResponse {
  final int code;
  final dynamic data;
  final String traceId;

  WechatArticlesPreviewResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory WechatArticlesPreviewResponse.fromJson(Map<String, dynamic> json) {
    return WechatArticlesPreviewResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('WechatArticlesPreviewResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('WechatArticlesPreviewResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('WechatArticlesPreviewResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class GitSyncsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  GitSyncsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory GitSyncsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return GitSyncsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('GitSyncsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: json['data'],
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('GitSyncsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class MarketListingsListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  MarketListingsListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory MarketListingsListResponse.fromJson(Map<String, dynamic> json) {
    return MarketListingsListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('MarketListingsListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('MarketListingsListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('MarketListingsListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class MarketSubscriptionsCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  MarketSubscriptionsCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory MarketSubscriptionsCreateResponse201.fromJson(Map<String, dynamic> json) {
    return MarketSubscriptionsCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('MarketSubscriptionsCreateResponse201.code is required');
        }
        return value;
      })(),
      data: json['data'],
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('MarketSubscriptionsCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class MediaTasksCreateResponse201 {
  final int code;
  final dynamic data;
  final String traceId;

  MediaTasksCreateResponse201({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory MediaTasksCreateResponse201.fromJson(Map<String, dynamic> json) {
    return MediaTasksCreateResponse201(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('MediaTasksCreateResponse201.code is required');
        }
        return value;
      })(),
      data: json['data'],
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('MediaTasksCreateResponse201.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class WikiPublicationsRetrieveResponse {
  final int code;
  final dynamic data;
  final String traceId;

  WikiPublicationsRetrieveResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory WikiPublicationsRetrieveResponse.fromJson(Map<String, dynamic> json) {
    return WikiPublicationsRetrieveResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('WikiPublicationsRetrieveResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('WikiPublicationsRetrieveResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('WikiPublicationsRetrieveResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class WikiPublicationsActivateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  WikiPublicationsActivateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory WikiPublicationsActivateResponse.fromJson(Map<String, dynamic> json) {
    return WikiPublicationsActivateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('WikiPublicationsActivateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('WikiPublicationsActivateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('WikiPublicationsActivateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class WikiPublicationsPauseResponse {
  final int code;
  final dynamic data;
  final String traceId;

  WikiPublicationsPauseResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory WikiPublicationsPauseResponse.fromJson(Map<String, dynamic> json) {
    return WikiPublicationsPauseResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('WikiPublicationsPauseResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('WikiPublicationsPauseResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('WikiPublicationsPauseResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class WikiSourceFilesPublishResponse {
  final int code;
  final dynamic data;
  final String traceId;

  WikiSourceFilesPublishResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory WikiSourceFilesPublishResponse.fromJson(Map<String, dynamic> json) {
    return WikiSourceFilesPublishResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('WikiSourceFilesPublishResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('WikiSourceFilesPublishResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('WikiSourceFilesPublishResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class WikiSourceFilesUnpublishResponse {
  final int code;
  final dynamic data;
  final String traceId;

  WikiSourceFilesUnpublishResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory WikiSourceFilesUnpublishResponse.fromJson(Map<String, dynamic> json) {
    return WikiSourceFilesUnpublishResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('WikiSourceFilesUnpublishResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('WikiSourceFilesUnpublishResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('WikiSourceFilesUnpublishResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class WikiSourceFilesVisibilityUpdateResponse {
  final int code;
  final dynamic data;
  final String traceId;

  WikiSourceFilesVisibilityUpdateResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory WikiSourceFilesVisibilityUpdateResponse.fromJson(Map<String, dynamic> json) {
    return WikiSourceFilesVisibilityUpdateResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('WikiSourceFilesVisibilityUpdateResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('WikiSourceFilesVisibilityUpdateResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('WikiSourceFilesVisibilityUpdateResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}

class WikiSourceFilesListResponse {
  final int code;
  final dynamic data;
  final String traceId;

  WikiSourceFilesListResponse({
    required this.code,
    required this.data,
    required this.traceId
  });

  factory WikiSourceFilesListResponse.fromJson(Map<String, dynamic> json) {
    return WikiSourceFilesListResponse(
      code: (() {
        final value = json['code'];
        if (value is! int) {
          throw FormatException('WikiSourceFilesListResponse.code is required');
        }
        return value;
      })(),
      data: (() {
        final map = _sdkworkAsMap(json['data']);
        if (map == null) {
          throw FormatException('WikiSourceFilesListResponse.data is required');
        }
        return map;
      })(),
      traceId: (() {
        final value = json['traceId']?.toString();
        if (value == null) {
          throw FormatException('WikiSourceFilesListResponse.traceId is required');
        }
        return value;
      })()
    );
  }

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'code': code,
      'data': data,
      'traceId': traceId,
    };
  }
}
