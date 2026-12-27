export interface KnowledgeSpaceCategoryRecord {
  id: string;
  uuid: string;
  /** Stable category code referenced by kb_space.category. */
  code: string;
  name: string;
  description?: string | null;
  sortOrder: number;
  /** True for platform-managed default categories, which may be renamed/reordered but not deleted. */
  isSystem: boolean;
}
