export interface CreateKnowledgeSpaceCategoryRequest {
  /** Category code; normalized to lowercase by the server. Must be unique within the caller's organization lane. */
  code: string;
  name: string;
  description?: string | null;
  sortOrder?: number;
}
