import React, { useEffect, useRef, useState } from 'react';
import {
  BarChart3,
  Check,
  ChevronDown,
  ChevronRight,
  Download,
  Edit2,
  Eye,
  File,
  FileBox,
  Folder,
  FolderTree,
  MoreHorizontal,
  RotateCcw,
  Save,
  Search,
  Settings,
  Star,
  Upload,
} from 'lucide-react';

/**
 * @typedef {'folder' | 'file'} TreeNodeType
 */

/**
 * @typedef {Object} FileTreeNode
 * @property {string} id
 * @property {string} name
 * @property {TreeNodeType} type
 * @property {string} [path]
 * @property {boolean} [isOpen]
 * @property {boolean} [isFavorite]
 * @property {boolean} [isVirtual]
 * @property {boolean} [isTemplate]
 * @property {File} [file]
 * @property {string[]} [sourceIds]
 * @property {FileTreeNode[]} [children]
 */

/**
 * @typedef {Object} DashboardFilters
 * @property {string} keyword
 * @property {string[]} years
 * @property {string[]} categories
 * @property {string} projectName
 * @property {string[]} progresses
 * @property {string} enterprise
 * @property {string[]} districts
 */

/**
 * @typedef {Object} DashboardRow
 * @property {number} id
 * @property {string} year
 * @property {string} district
 * @property {string} category
 * @property {string} name
 * @property {string} enterprise
 * @property {string} progress
 */

/**
 * @typedef {Object} WorkspaceViewProps
 * @property {FileTreeNode[]} favoriteNodes
 * @property {FileTreeNode[]} templateNodes
 * @property {FileTreeNode[]} previewNodes
 * @property {string} favoriteSearch
 * @property {string} selectedNodeId
 * @property {boolean} isBusy
 * @property {boolean} canGenerateFolder
 * @property {boolean} canSaveTemplate
 * @property {string} lastImportedXmindName
 * @property {{ x: number, y: number, node: FileTreeNode, scope: string } | null} contextMenu
 * @property {(value: string) => void} onFavoriteSearchChange
 * @property {(node: FileTreeNode, scope: string) => void} onTreeNodeClick
 * @property {(node: FileTreeNode, scope: string) => void} onTreeNodeDoubleClick
 * @property {(event: React.MouseEvent, node: FileTreeNode, scope: string) => void} onTreeNodeContextMenu
 * @property {(event: React.DragEvent, node: FileTreeNode, scope: string) => void} onTreeNodeDragStart
 * @property {(event: React.DragEvent, node: FileTreeNode | null, scope: string) => void} onTreeNodeDrop
 * @property {(event: React.DragEvent) => void} onTreeNodeDragOver
 * @property {() => void} onPickLocalFolder
 * @property {(file: File) => void} onImportXmind
 * @property {(treeNode: FileTreeNode) => void} onGenerateFolder
 * @property {(treeNode: FileTreeNode) => void} onSaveTemplate
 * @property {(node: FileTreeNode) => void} onToggleFavorite
 * @property {(action: 'favorite' | 'copyPath' | 'openLocation', node: FileTreeNode) => void} onContextMenuAction
 * @property {() => void} onCloseContextMenu
 */

/**
 * @typedef {Object} DashboardViewProps
 * @property {DashboardFilters} filters
 * @property {{ years: string[], categories: string[], progresses: string[], districts: string[] }} filterOptions
 * @property {DashboardRow[]} tableData
 * @property {number} totalRecordCount
 * @property {number} pageNumber
 * @property {number} pageSize
 * @property {(field: keyof DashboardFilters, value: string | string[]) => void} onFilterChange
 * @property {(filterParams: DashboardFilters) => void} onSearch
 * @property {() => void} onReset
 * @property {(filterParams: DashboardFilters) => void} onExport
 * @property {(pageNumber: number, pageSize: number) => void} onPageChange
 * @property {(id: number) => void} onViewItem
 * @property {(id: number) => void} onEditItem
 */

let nodeSeed = 0;

const DEFAULT_DASHBOARD_FILTERS = {
  keyword: '',
  years: [],
  categories: [],
  projectName: '',
  progresses: [],
  enterprise: '',
  districts: [],
};

const DASHBOARD_FILTER_OPTIONS = {
  years: ['2026', '2025', '2024', '2023'],
  categories: ['祖冲之攻关计划', '重点研发计划', '科技合作项目', '企业技术中心项目'],
  progresses: ['进行中', '已验收', '未开始'],
  districts: ['高新区', '经开区', '主城区', '周市镇'],
};

const MOCK_WORKSPACE_TREE = [
  {
    id: 'seed-project-root',
    name: '我的项目库',
    type: 'folder',
    path: '我的项目库',
    isOpen: true,
    children: [
      {
        id: 'seed-project-book',
        name: '2025申报书.pdf',
        type: 'file',
        path: '我的项目库/2025申报书.pdf',
      },
      {
        id: 'seed-project-xmind',
        name: '技术路线图.xmind',
        type: 'file',
        path: '我的项目库/技术路线图.xmind',
      },
      {
        id: 'seed-project-support',
        name: '支撑材料',
        type: 'folder',
        path: '我的项目库/支撑材料',
        isOpen: true,
        children: [
          {
            id: 'seed-project-doc',
            name: '检测报告.docx',
            type: 'file',
            path: '我的项目库/支撑材料/检测报告.docx',
          },
          {
            id: 'seed-project-appendix',
            name: '附件归档',
            type: 'folder',
            path: '我的项目库/支撑材料/附件归档',
            isOpen: false,
            children: [
              {
                id: 'seed-project-excel',
                name: '预算明细.xlsx',
                type: 'file',
                path: '我的项目库/支撑材料/附件归档/预算明细.xlsx',
              },
            ],
          },
        ],
      },
    ],
  },
];

const MOCK_TEMPLATE_TREE = [
  {
    id: 'seed-template-root',
    name: '申报模板',
    type: 'folder',
    path: '申报模板',
    isOpen: true,
    isTemplate: true,
    children: [
      {
        id: 'seed-template-01',
        name: '基础资料',
        type: 'folder',
        path: '申报模板/基础资料',
        isOpen: true,
        children: [
          {
            id: 'seed-template-02',
            name: '营业执照',
            type: 'folder',
            path: '申报模板/基础资料/营业执照',
            isOpen: false,
            children: [],
          },
        ],
      },
      {
        id: 'seed-template-03',
        name: '财务资料',
        type: 'folder',
        path: '申报模板/财务资料',
        isOpen: false,
        children: [],
      },
    ],
  },
];

const MOCK_TABLE_DATA = [
  {
    id: 1,
    year: '2025',
    district: '高新区',
    category: '祖冲之攻关计划',
    name: '面向高端科学仪器的高性能气相色谱系统',
    enterprise: '苏州清碳科技有限公司',
    progress: '进行中',
  },
  {
    id: 2,
    year: '2025',
    district: '经开区',
    category: '祖冲之攻关计划',
    name: '6400MT/s 速率 DDR5 内存接口芯片研发',
    enterprise: '瀚起电子科技(昆山)有限公司',
    progress: '已验收',
  },
  {
    id: 3,
    year: '2025',
    district: '主城区',
    category: '科技合作项目',
    name: '无人机集群智能协同技术研究',
    enterprise: '江苏智云天工科技有限公司',
    progress: '进行中',
  },
  {
    id: 4,
    year: '2024',
    district: '高新区',
    category: '重点研发计划',
    name: '新能源汽车核心部件轻量化技术开发',
    enterprise: '昆山长鹰新材料科技股份有限公司',
    progress: '已验收',
  },
  {
    id: 5,
    year: '2024',
    district: '周市镇',
    category: '企业技术中心项目',
    name: '5G 通信基站用高频高速覆铜板研发',
    enterprise: '苏州生益科技有限公司',
    progress: '未开始',
  },
  {
    id: 6,
    year: '2026',
    district: '经开区',
    category: '重点研发计划',
    name: '智能制造工艺数字孪生平台建设',
    enterprise: '昆山智造研究院',
    progress: '进行中',
  },
];

function createId(prefix = 'node') {
  nodeSeed += 1;
  return `${prefix}-${nodeSeed}`;
}

function cloneNode(node, extra = {}) {
  return {
    ...node,
    ...extra,
    id: extra.id || createId(node.type),
    sourceIds: extra.sourceIds || node.sourceIds || [node.id],
    children: node.children ? node.children.map((child) => cloneNode(child)) : [],
  };
}

function cloneTree(nodes, extra = {}) {
  return nodes.map((node) => cloneNode(node, extra));
}

function flattenNodes(nodes) {
  return nodes.flatMap((node) => [node, ...(node.children ? flattenNodes(node.children) : [])]);
}

function findNodeById(nodes, nodeId) {
  for (const node of nodes) {
    if (node.id === nodeId) {
      return node;
    }
    if (node.children?.length) {
      const childMatch = findNodeById(node.children, nodeId);
      if (childMatch) {
        return childMatch;
      }
    }
  }
  return null;
}

function updateNodeById(nodes, nodeId, updater) {
  return nodes.map((node) => {
    if (node.id === nodeId) {
      return updater(node);
    }
    if (node.children?.length) {
      return {
        ...node,
        children: updateNodeById(node.children, nodeId, updater),
      };
    }
    return node;
  });
}

function filterTree(nodes, keyword) {
  if (!keyword.trim()) {
    return nodes;
  }
  const lowerKeyword = keyword.trim().toLowerCase();
  return nodes
    .map((node) => {
      const childMatches = node.children ? filterTree(node.children, keyword) : [];
      const currentMatch =
        node.name.toLowerCase().includes(lowerKeyword) ||
        (node.path && node.path.toLowerCase().includes(lowerKeyword));
      if (!currentMatch && childMatches.length === 0) {
        return null;
      }
      return {
        ...node,
        isOpen: true,
        children: childMatches,
      };
    })
    .filter(Boolean);
}

function sortTree(nodes) {
  return [...nodes]
    .sort((left, right) => {
      if (left.type === right.type) {
        return left.name.localeCompare(right.name, 'zh-CN');
      }
      return left.type === 'folder' ? -1 : 1;
    })
    .map((node) => ({
      ...node,
      children: node.children ? sortTree(node.children) : [],
    }));
}

function buildTreeFromFileList(fileList) {
  /** @type {FileTreeNode[]} */
  const roots = [];

  Array.from(fileList).forEach((file) => {
    const relativePath = file.webkitRelativePath || file.name;
    const parts = relativePath.split('/').filter(Boolean);
    let currentLevel = roots;
    let currentPath = '';

    parts.forEach((part, index) => {
      currentPath = currentPath ? `${currentPath}/${part}` : part;
      const isFile = index === parts.length - 1;

      if (isFile) {
        currentLevel.push({
          id: createId('file'),
          name: part,
          type: 'file',
          path: currentPath,
          file,
        });
        return;
      }

      let folder = currentLevel.find(
        (item) => item.type === 'folder' && item.name === part && item.path === currentPath,
      );
      if (!folder) {
        folder = {
          id: createId('folder'),
          name: part,
          type: 'folder',
          path: currentPath,
          isOpen: index < 2,
          children: [],
        };
        currentLevel.push(folder);
      }
      currentLevel = folder.children;
    });
  });

  return sortTree(roots);
}

function sanitizeFolderTree(nodes) {
  return nodes
    .filter((node) => node.type === 'folder')
    .map((node) => ({
      ...node,
      children: sanitizeFolderTree(node.children || []),
    }));
}

function buildVirtualRootNode(children, name = '当前画布') {
  return {
    id: createId('root'),
    name,
    type: 'folder',
    path: name,
    isOpen: true,
    children,
  };
}

function hasTreeContent(nodes) {
  return Array.isArray(nodes) && nodes.length > 0;
}

function createVirtualGroupNode(targetNode, draggedNode, prefix) {
  return {
    id: createId('virtual-group'),
    name: `${prefix}：${targetNode.name} + ${draggedNode.name}`,
    type: 'folder',
    path: `${prefix}/${targetNode.name}+${draggedNode.name}`,
    isOpen: true,
    isVirtual: true,
    sourceIds: [
      ...new Set([...(targetNode.sourceIds || [targetNode.id]), ...(draggedNode.sourceIds || [draggedNode.id])]),
    ],
    children: [
      cloneNode(targetNode, { isOpen: true, isVirtual: true }),
      cloneNode(draggedNode, { isOpen: true, isVirtual: true }),
    ],
  };
}

function collectFilterParams(filters) {
  return {
    keyword: filters.keyword.trim(),
    years: [...filters.years],
    categories: [...filters.categories],
    projectName: filters.projectName.trim(),
    progresses: [...filters.progresses],
    enterprise: filters.enterprise.trim(),
    districts: [...filters.districts],
  };
}

function applyDashboardFilters(rows, filters) {
  const params = collectFilterParams(filters);
  return rows.filter((row) => {
    const keywordMatch =
      !params.keyword ||
      [row.name, row.enterprise, row.category, row.district].some((value) =>
        value.toLowerCase().includes(params.keyword.toLowerCase()),
      );
    const yearMatch = params.years.length === 0 || params.years.includes(row.year);
    const categoryMatch = params.categories.length === 0 || params.categories.includes(row.category);
    const nameMatch =
      !params.projectName || row.name.toLowerCase().includes(params.projectName.toLowerCase());
    const progressMatch =
      params.progresses.length === 0 || params.progresses.includes(row.progress);
    const enterpriseMatch =
      !params.enterprise ||
      row.enterprise.toLowerCase().includes(params.enterprise.toLowerCase());
    const districtMatch =
      params.districts.length === 0 || params.districts.includes(row.district);

    return (
      keywordMatch &&
      yearMatch &&
      categoryMatch &&
      nameMatch &&
      progressMatch &&
      enterpriseMatch &&
      districtMatch
    );
  });
}

function downloadTextFile(filename, content, mimeType) {
  const blob = new Blob([content], { type: mimeType });
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = filename;
  link.click();
  URL.revokeObjectURL(url);
}

async function createFoldersFromTree(directoryHandle, nodes) {
  for (const node of nodes) {
    if (node.type !== 'folder') {
      continue;
    }
    const nextDirectory = await directoryHandle.getDirectoryHandle(node.name, { create: true });
    await createFoldersFromTree(nextDirectory, node.children || []);
  }
}

function createMockXmindTree(fileName) {
  const topicName = fileName.replace(/\.xmind$/i, '') || '导入脑图';
  return [
    {
      id: createId('xmind-root'),
      name: topicName,
      type: 'folder',
      path: topicName,
      isOpen: true,
      children: [
        {
          id: createId('xmind-node'),
          name: '申报材料',
          type: 'folder',
          path: `${topicName}/申报材料`,
          isOpen: true,
          children: [
            {
              id: createId('xmind-node'),
              name: '项目简介',
              type: 'folder',
              path: `${topicName}/申报材料/项目简介`,
              isOpen: false,
              children: [],
            },
            {
              id: createId('xmind-node'),
              name: '附件清单',
              type: 'folder',
              path: `${topicName}/申报材料/附件清单`,
              isOpen: false,
              children: [],
            },
          ],
        },
        {
          id: createId('xmind-node'),
          name: '立项流程',
          type: 'folder',
          path: `${topicName}/立项流程`,
          isOpen: false,
          children: [],
        },
      ],
    },
  ];
}

function toggleOpen(nodes, nodeId) {
  return updateNodeById(nodes, nodeId, (node) => ({
    ...node,
    isOpen: !node.isOpen,
  }));
}

function isNodeFavorited(node, favoriteNodes) {
  const sourceIds = new Set(node.sourceIds || [node.id]);
  return flattenNodes(favoriteNodes).some((favoriteNode) =>
    (favoriteNode.sourceIds || [favoriteNode.id]).some((id) => sourceIds.has(id)),
  );
}

function progressClassName(progress) {
  if (progress === '已验收') {
    return 'bg-emerald-100 text-emerald-700';
  }
  if (progress === '未开始') {
    return 'bg-gray-100 text-gray-600';
  }
  return 'bg-blue-100 text-blue-700';
}

function TabButton({ icon, label, isActive, onClick }) {
  return (
    <button
      onClick={onClick}
      className={`flex items-center gap-2 px-6 py-2.5 text-sm font-medium rounded-t-lg border-b-2 transition-all ${
        isActive
          ? 'bg-white text-blue-600 border-blue-600 shadow-[0_-2px_10px_rgba(0,0,0,0.03)] z-10'
          : 'bg-transparent text-gray-500 border-transparent hover:bg-gray-100 hover:text-gray-700'
      }`}
    >
      {icon}
      {label}
    </button>
  );
}

function ActionButton({ icon, label, desc, primary, disabled, onClick }) {
  return (
    <button
      onClick={onClick}
      disabled={disabled}
      className={`flex flex-col items-center justify-center w-40 h-[4.75rem] rounded-xl border transition-all group ${
        disabled
          ? 'bg-gray-100 border-gray-200 text-gray-400 cursor-not-allowed'
          : primary
            ? 'bg-blue-600 border-blue-600 text-white hover:bg-blue-700 shadow-lg shadow-blue-200'
            : 'bg-white border-gray-200 text-gray-700 hover:border-blue-400 hover:text-blue-600 hover:shadow-md'
      }`}
    >
      <div className="flex items-center gap-2 text-sm font-bold mb-0.5">
        <span className={disabled ? 'text-gray-400' : primary ? 'text-white' : 'text-blue-600'}>
          {icon}
        </span>
        {label}
      </div>
      <span className={`text-[10px] ${disabled ? 'text-gray-400' : primary ? 'text-blue-100' : 'text-gray-400'}`}>
        {desc}
      </span>
    </button>
  );
}

function TextFilter({ label, value, placeholder, onChange }) {
  return (
    <div className="flex flex-col gap-1.5">
      <span className="text-xs font-semibold text-gray-500 uppercase tracking-wider">{label}</span>
      <input
        type="text"
        value={value}
        placeholder={placeholder}
        onChange={(event) => onChange(event.target.value)}
        className="bg-white border border-gray-300 text-sm text-gray-900 rounded-md px-3 py-2 focus:outline-none focus:border-blue-500 focus:ring-2 focus:ring-blue-100 h-[38px] placeholder-gray-400 transition-all"
      />
    </div>
  );
}

function MultiSelectFilter({ label, options, selectedValues, onChange }) {
  const [isOpen, setIsOpen] = useState(false);

  function toggleOption(option) {
    if (selectedValues.includes(option)) {
      onChange(selectedValues.filter((item) => item !== option));
      return;
    }
    onChange([...selectedValues, option]);
  }

  return (
    <div className="flex flex-col gap-1.5 relative">
      <span className="text-xs font-semibold text-gray-500 uppercase tracking-wider">{label}</span>
      <div
        className="bg-white border border-gray-300 text-sm rounded-md px-3 py-2 flex justify-between items-center cursor-pointer hover:border-blue-400 focus-within:ring-2 focus-within:ring-blue-100 transition-all h-[38px]"
        onClick={() => setIsOpen((prev) => !prev)}
      >
        <span className={`truncate mr-2 ${selectedValues.length ? 'text-gray-900' : 'text-gray-400'}`}>
          {selectedValues.length === 0
            ? `全部${label}`
            : selectedValues.length === 1
              ? selectedValues[0]
              : `已选 ${selectedValues.length} 项`}
        </span>
        <ChevronDown
          size={14}
          className={`text-gray-400 transition-transform duration-200 ${isOpen ? 'rotate-180' : ''}`}
        />
      </div>

      {isOpen && (
        <>
          <div className="fixed inset-0 z-20" onClick={() => setIsOpen(false)}></div>
          <div className="absolute top-[64px] left-0 w-full bg-white border border-gray-200 rounded-md shadow-xl z-30 max-h-56 overflow-y-auto py-1">
            {options.map((option) => (
              <div
                key={option}
                className="flex items-center px-3 py-2.5 hover:bg-blue-50 cursor-pointer text-sm text-gray-700 transition-colors"
                onClick={() => toggleOption(option)}
              >
                <div
                  className={`w-4 h-4 rounded border mr-3 flex items-center justify-center shrink-0 transition-all ${
                    selectedValues.includes(option)
                      ? 'bg-blue-600 border-blue-600 text-white'
                      : 'border-gray-300 bg-white'
                  }`}
                >
                  {selectedValues.includes(option) && <Check size={12} strokeWidth={3} />}
                </div>
                <span className="truncate">{option}</span>
              </div>
            ))}
          </div>
        </>
      )}
    </div>
  );
}

function TreeList({
  nodes,
  scope,
  level = 0,
  selectedNodeId,
  onNodeClick,
  onNodeDoubleClick,
  onNodeContextMenu,
  onNodeDragStart,
  onNodeDrop,
  onNodeDragOver,
  onToggleFavorite,
  favoriteNodes,
}) {
  return nodes.map((node) => {
    const isSelected = selectedNodeId === node.id;
    const isFavorite = isNodeFavorited(node, favoriteNodes);

    return (
      <div key={node.id}>
        <div
          className={`group flex items-center justify-between py-1.5 px-2 rounded-md cursor-pointer transition-colors ${
            isSelected ? 'bg-blue-50 ring-1 ring-blue-200' : 'hover:bg-black/5'
          }`}
          style={{ paddingLeft: `${level * 16 + 8}px` }}
          onClick={() => onNodeClick(node, scope)}
          onDoubleClick={() => onNodeDoubleClick(node, scope)}
          onContextMenu={(event) => onNodeContextMenu(event, node, scope)}
          draggable
          onDragStart={(event) => onNodeDragStart(event, node, scope)}
          onDragOver={onNodeDragOver}
          onDrop={(event) => onNodeDrop(event, node, scope)}
        >
          <div className="flex items-center gap-2 overflow-hidden">
            {node.type === 'folder' ? (
              <span className="text-gray-500 w-4 h-4 flex items-center justify-center">
                {node.isOpen ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
              </span>
            ) : (
              <span className="w-4 h-4"></span>
            )}

            <span className={node.type === 'folder' ? 'text-blue-500' : 'text-gray-500'}>
              {node.type === 'folder' ? <Folder size={16} fill={node.isOpen ? 'currentColor' : 'none'} /> : <File size={14} />}
            </span>

            <span className="text-sm text-gray-700 truncate select-none group-hover:text-black">
              {node.name}
            </span>
          </div>

          <div className="hidden group-hover:flex items-center gap-1 text-gray-400 pr-1">
            <button
              type="button"
              className={`transition-colors ${isFavorite ? 'text-yellow-500' : 'hover:text-yellow-500'}`}
              title={isFavorite ? '取消收藏' : '收藏节点'}
              onClick={(event) => {
                event.stopPropagation();
                onToggleFavorite(node);
              }}
            >
              <Star size={14} fill={isFavorite ? 'currentColor' : 'none'} />
            </button>
            <MoreHorizontal size={14} className="hover:text-gray-700 transition-colors" title="更多操作" />
          </div>
        </div>

        {node.type === 'folder' && node.isOpen && node.children?.length > 0 && (
          <div className="flex flex-col mt-0.5">
            <TreeList
              nodes={node.children}
              scope={scope}
              level={level + 1}
              selectedNodeId={selectedNodeId}
              onNodeClick={onNodeClick}
              onNodeDoubleClick={onNodeDoubleClick}
              onNodeContextMenu={onNodeContextMenu}
              onNodeDragStart={onNodeDragStart}
              onNodeDrop={onNodeDrop}
              onNodeDragOver={onNodeDragOver}
              onToggleFavorite={onToggleFavorite}
              favoriteNodes={favoriteNodes}
            />
          </div>
        )}
      </div>
    );
  });
}

/**
 * @param {WorkspaceViewProps} props
 */
function WorkspaceView(props) {
  const filteredFavorites = filterTree(props.favoriteNodes, props.favoriteSearch);
  const filteredTemplates = filterTree(props.templateNodes, props.favoriteSearch);
  const previewRoot = buildVirtualRootNode(props.previewNodes);

  return (
    <div className="flex-1 flex gap-4 h-full overflow-hidden" onClick={props.onCloseContextMenu}>
      <div className="w-80 flex-shrink-0 bg-white border border-gray-200 rounded-2xl shadow-sm flex flex-col overflow-hidden relative">
        <div className="p-4 border-b border-gray-100 bg-gray-50/50">
          <div className="relative">
            <input
              type="text"
              value={props.favoriteSearch}
              onChange={(event) => props.onFavoriteSearchChange(event.target.value)}
              placeholder="搜索收藏节点或模板..."
              className="w-full pl-9 pr-3 py-2 bg-white border border-gray-200 rounded-lg text-sm focus:outline-none focus:ring-2 focus:ring-blue-500/20 focus:border-blue-500 transition-all"
            />
            <Search size={16} className="absolute left-3 top-2.5 text-gray-400" />
          </div>
        </div>

        <div
          className="flex-1 overflow-y-auto p-3 scrollbar-thin"
          onDragOver={props.onTreeNodeDragOver}
          onDrop={(event) => props.onTreeNodeDrop(event, null, 'favorites')}
        >
          <div className="text-[11px] font-bold text-gray-400 mb-3 px-2 uppercase tracking-widest">
            收藏栏
          </div>
          {filteredFavorites.length > 0 ? (
            <TreeList
              nodes={filteredFavorites}
              scope="favorites"
              selectedNodeId={props.selectedNodeId}
              onNodeClick={props.onTreeNodeClick}
              onNodeDoubleClick={props.onTreeNodeDoubleClick}
              onNodeContextMenu={props.onTreeNodeContextMenu}
              onNodeDragStart={props.onTreeNodeDragStart}
              onNodeDrop={props.onTreeNodeDrop}
              onNodeDragOver={props.onTreeNodeDragOver}
              onToggleFavorite={props.onToggleFavorite}
              favoriteNodes={props.favoriteNodes}
            />
          ) : (
            <div className="px-2 py-3 text-sm text-gray-400">暂无匹配的收藏节点</div>
          )}

          <div className="text-[11px] font-bold text-gray-400 mt-6 mb-3 px-2 uppercase tracking-widest">
            模板栏
          </div>
          {filteredTemplates.length > 0 ? (
            <TreeList
              nodes={filteredTemplates}
              scope="templates"
              selectedNodeId={props.selectedNodeId}
              onNodeClick={props.onTreeNodeClick}
              onNodeDoubleClick={props.onTreeNodeDoubleClick}
              onNodeContextMenu={props.onTreeNodeContextMenu}
              onNodeDragStart={props.onTreeNodeDragStart}
              onNodeDrop={props.onTreeNodeDrop}
              onNodeDragOver={props.onTreeNodeDragOver}
              onToggleFavorite={props.onToggleFavorite}
              favoriteNodes={props.favoriteNodes}
            />
          ) : (
            <div className="px-2 py-3 text-sm text-gray-400">暂无模板</div>
          )}
        </div>
      </div>

      <div className="flex-1 flex flex-col gap-4 min-w-0">
        <div className="flex gap-3">
          <div className="flex-1 relative">
            <input
              type="text"
              value={previewRoot.children?.[0]?.path || ''}
              readOnly
              placeholder="选取本地目录或导入 XMind 后将在这里显示路径..."
              className="w-full px-5 py-2.5 bg-white border border-gray-200 rounded-xl shadow-sm text-sm focus:outline-none"
            />
            <Search size={18} className="absolute right-4 top-3 text-gray-400" />
          </div>
          <button
            onClick={props.onPickLocalFolder}
            className="flex items-center gap-2 px-5 py-2.5 bg-white border border-gray-200 rounded-xl shadow-sm text-sm font-bold text-gray-700 hover:bg-gray-50 active:scale-95 transition-all"
          >
            <Upload size={18} className="text-blue-600" />
            选取本地目录
          </button>
        </div>

        <div
          className="flex-1 bg-white border border-gray-200 rounded-2xl shadow-sm p-6 relative overflow-hidden"
          onDragOver={props.onTreeNodeDragOver}
          onDrop={(event) => props.onTreeNodeDrop(event, null, 'preview')}
        >
          {props.previewNodes.length === 0 ? (
            <div className="h-full flex items-center justify-center">
              <div className="text-center max-w-sm">
                <div className="w-20 h-20 bg-blue-50 rounded-full flex items-center justify-center mx-auto mb-6">
                  <FolderTree size={36} className="text-blue-500 opacity-60" />
                </div>
                <p className="text-xl font-bold text-gray-800 mb-2">文件画布预览</p>
                <p className="text-sm text-gray-500 leading-relaxed">
                  这里会展示本地目录树、收藏拖拽组合结果，或导入 XMind 后的文件夹结构。
                </p>
              </div>
            </div>
          ) : (
            <div className="h-full overflow-y-auto scrollbar-thin">
              <div className="flex items-center justify-between mb-4 pb-3 border-b border-gray-100">
                <div>
                  <div className="text-sm font-bold text-gray-800">当前预览</div>
                  <div className="text-xs text-gray-400">支持选中、双击打开、右键菜单、拖拽组合</div>
                </div>
                {props.isBusy && <div className="text-xs text-blue-600 font-medium">处理中...</div>}
              </div>
              <TreeList
                nodes={props.previewNodes}
                scope="preview"
                selectedNodeId={props.selectedNodeId}
                onNodeClick={props.onTreeNodeClick}
                onNodeDoubleClick={props.onTreeNodeDoubleClick}
                onNodeContextMenu={props.onTreeNodeContextMenu}
                onNodeDragStart={props.onTreeNodeDragStart}
                onNodeDrop={props.onTreeNodeDrop}
                onNodeDragOver={props.onTreeNodeDragOver}
                onToggleFavorite={props.onToggleFavorite}
                favoriteNodes={props.favoriteNodes}
              />
            </div>
          )}

          {props.contextMenu && (
            <div
              className="absolute w-48 bg-white border border-gray-200 rounded-xl shadow-xl z-40 overflow-hidden"
              style={{ left: props.contextMenu.x, top: props.contextMenu.y }}
              onClick={(event) => event.stopPropagation()}
            >
              <button
                className="w-full text-left px-4 py-2.5 text-sm hover:bg-gray-50"
                onClick={() => props.onContextMenuAction('favorite', props.contextMenu.node)}
              >
                收藏节点
              </button>
              <button
                className="w-full text-left px-4 py-2.5 text-sm hover:bg-gray-50"
                onClick={() => props.onContextMenuAction('copyPath', props.contextMenu.node)}
              >
                复制路径
              </button>
              <button
                className="w-full text-left px-4 py-2.5 text-sm hover:bg-gray-50"
                onClick={() => props.onContextMenuAction('openLocation', props.contextMenu.node)}
              >
                打开文件所在位置
              </button>
            </div>
          )}
        </div>

        <div className="h-28 bg-white border border-gray-200 rounded-2xl shadow-sm flex items-center justify-center gap-8 px-8">
          <label className="cursor-pointer">
            <ActionButton
              icon={<Download size={18} />}
              label="导入 XMind"
              desc={props.lastImportedXmindName || '解析脑图生成虚拟目录'}
              onClick={() => {}}
            />
            <input
              type="file"
              accept=".xmind"
              className="hidden"
              onChange={(event) => {
                const file = event.target.files?.[0];
                if (!file) {
                  return;
                }
                props.onImportXmind(file);
                event.target.value = '';
              }}
            />
          </label>
          <ActionButton
            icon={<FolderTree size={18} />}
            label="生成目录"
            desc="仅按文件夹结构创建目录"
            primary
            disabled={!props.canGenerateFolder}
            onClick={() => props.onGenerateFolder(previewRoot)}
          />
          <ActionButton
            icon={<Save size={18} />}
            label="存为模板"
            desc="保存当前画布结构供复用"
            disabled={!props.canSaveTemplate}
            onClick={() => props.onSaveTemplate(previewRoot)}
          />
        </div>
      </div>
    </div>
  );
}

function Pagination({ pageNumber, pageSize, totalCount, onPageChange }) {
  const totalPages = Math.max(1, Math.ceil(totalCount / pageSize));
  const pages = [];
  const start = Math.max(1, pageNumber - 1);
  const end = Math.min(totalPages, start + 2);

  for (let page = start; page <= end; page += 1) {
    pages.push(page);
  }

  return (
    <div className="bg-gray-50 border-t border-gray-100 px-6 py-4 flex items-center justify-between shrink-0">
      <div className="text-xs text-gray-400 font-medium">
        共计 <span className="text-gray-800">{totalCount.toLocaleString('zh-CN')}</span> 条数据记录
      </div>
      <div className="flex items-center gap-2">
        <button
          onClick={() => onPageChange(Math.max(1, pageNumber - 1), pageSize)}
          disabled={pageNumber === 1}
          className={`w-8 h-8 flex items-center justify-center border border-gray-200 rounded-lg ${
            pageNumber === 1 ? 'bg-white text-gray-400 cursor-not-allowed' : 'bg-white text-gray-600 hover:bg-gray-50'
          }`}
        >
          <ChevronRight size={16} className="rotate-180" />
        </button>
        {pages.map((page) => (
          <button
            key={page}
            onClick={() => onPageChange(page, pageSize)}
            className={`w-8 h-8 flex items-center justify-center rounded-lg text-xs font-bold ${
              page === pageNumber
                ? 'bg-blue-600 text-white shadow-md shadow-blue-100'
                : 'bg-white border border-gray-200 text-gray-600 hover:bg-gray-50'
            }`}
          >
            {page}
          </button>
        ))}
        <button
          onClick={() => onPageChange(Math.min(totalPages, pageNumber + 1), pageSize)}
          disabled={pageNumber === totalPages}
          className={`w-8 h-8 flex items-center justify-center border border-gray-200 rounded-lg ${
            pageNumber === totalPages
              ? 'bg-white text-gray-400 cursor-not-allowed'
              : 'bg-white text-gray-600 hover:bg-gray-50'
          }`}
        >
          <ChevronRight size={16} />
        </button>
      </div>
    </div>
  );
}

/**
 * @param {DashboardViewProps} props
 */
function DashboardView(props) {
  const filterParams = collectFilterParams(props.filters);

  return (
    <div className="flex-1 flex flex-col gap-4 overflow-hidden">
      <div className="bg-white p-6 border border-gray-200 rounded-2xl shadow-sm flex flex-col gap-5 shrink-0">
        <div className="flex items-center gap-4">
          <div className="relative flex-1">
            <input
              type="text"
              value={props.filters.keyword}
              placeholder="输入项目关键字搜索全局数据..."
              onChange={(event) => props.onFilterChange('keyword', event.target.value)}
              className="w-full pl-10 pr-4 py-2.5 bg-gray-50 border border-transparent rounded-xl text-sm focus:outline-none focus:ring-2 focus:ring-blue-500/20 focus:bg-white focus:border-blue-500 transition-all"
            />
            <Search size={18} className="absolute left-3.5 top-3 text-gray-400" />
          </div>
          <div className="flex gap-2">
            <button
              onClick={props.onReset}
              className="flex items-center gap-1.5 px-5 py-2.5 bg-white border border-gray-200 text-gray-600 rounded-xl text-sm font-bold hover:bg-gray-50 transition-all"
            >
              <RotateCcw size={16} />
              重置
            </button>
            <button
              onClick={() => props.onSearch(filterParams)}
              className="flex items-center gap-1.5 px-6 py-2.5 bg-blue-600 text-white rounded-xl text-sm font-bold hover:bg-blue-700 shadow-lg shadow-blue-100 active:scale-95 transition-all"
            >
              执行搜索
            </button>
            <button
              onClick={() => props.onExport(filterParams)}
              className="flex items-center gap-1.5 px-5 py-2.5 bg-white border border-gray-200 text-gray-600 rounded-xl text-sm font-bold hover:bg-gray-50 transition-all"
            >
              <Download size={16} />
              导出
            </button>
          </div>
        </div>

        <div className="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-6 gap-4 pt-4 border-t border-gray-100">
          <MultiSelectFilter
            label="年度"
            options={props.filterOptions.years}
            selectedValues={props.filters.years}
            onChange={(value) => props.onFilterChange('years', value)}
          />
          <MultiSelectFilter
            label="项目类别"
            options={props.filterOptions.categories}
            selectedValues={props.filters.categories}
            onChange={(value) => props.onFilterChange('categories', value)}
          />
          <TextFilter
            label="项目名称"
            value={props.filters.projectName}
            placeholder="输入项目名称..."
            onChange={(value) => props.onFilterChange('projectName', value)}
          />
          <MultiSelectFilter
            label="项目进度"
            options={props.filterOptions.progresses}
            selectedValues={props.filters.progresses}
            onChange={(value) => props.onFilterChange('progresses', value)}
          />
          <TextFilter
            label="企业名称"
            value={props.filters.enterprise}
            placeholder="输入企业名称..."
            onChange={(value) => props.onFilterChange('enterprise', value)}
          />
          <MultiSelectFilter
            label="区镇"
            options={props.filterOptions.districts}
            selectedValues={props.filters.districts}
            onChange={(value) => props.onFilterChange('districts', value)}
          />
        </div>
      </div>
      <div className="flex-1 bg-white border border-gray-200 rounded-2xl shadow-sm flex flex-col overflow-hidden">
        <div className="flex-1 overflow-auto scrollbar-thin">
          <table className="w-full text-sm text-left">
            <thead className="text-[11px] uppercase tracking-wider text-gray-400 bg-gray-50 sticky top-0 z-10">
              <tr>
                <th className="px-6 py-4 font-bold border-b border-gray-100 text-center w-16">#</th>
                <th className="px-4 py-4 font-bold border-b border-gray-100">年度 / 区镇</th>
                <th className="px-4 py-4 font-bold border-b border-gray-100">项目类别</th>
                <th className="px-4 py-4 font-bold border-b border-gray-100">项目名称 / 企业名称</th>
                <th className="px-4 py-4 font-bold border-b border-gray-100">项目进度</th>
                <th className="px-6 py-4 font-bold border-b border-gray-100 text-center w-40">操作管理</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-gray-50">
              {props.tableData.map((row, index) => (
                <tr key={row.id} className="hover:bg-blue-50/30 transition-colors group">
                  <td className="px-6 py-4 text-center text-gray-400 font-mono">
                    {(props.pageNumber - 1) * props.pageSize + index + 1}
                  </td>
                  <td className="px-4 py-4">
                    <div className="text-gray-900 font-medium">{row.year}</div>
                    <div className="text-xs text-gray-400">{row.district}</div>
                  </td>
                  <td className="px-4 py-4">
                    <span className="text-gray-600">{row.category}</span>
                  </td>
                  <td className="px-4 py-4">
                    <div className="text-gray-900 font-bold truncate max-w-xs" title={row.name}>
                      {row.name}
                    </div>
                    <div className="text-xs text-blue-500 font-medium truncate max-w-xs">{row.enterprise}</div>
                  </td>
                  <td className="px-4 py-4">
                    <div
                      className={`inline-flex items-center px-2.5 py-0.5 rounded-full text-[11px] font-bold ${progressClassName(
                        row.progress,
                      )}`}
                    >
                      {row.progress}
                    </div>
                  </td>
                  <td className="px-6 py-4">
                    <div className="flex items-center justify-center gap-4 opacity-0 group-hover:opacity-100 transition-opacity">
                      <button
                        onClick={() => props.onViewItem(row.id)}
                        className="flex items-center gap-1 text-blue-600 hover:text-blue-800 font-bold"
                      >
                        <Eye size={14} />
                        <span className="text-xs">详情</span>
                      </button>
                      <button
                        onClick={() => props.onEditItem(row.id)}
                        className="flex items-center gap-1 text-blue-600 hover:text-blue-800 font-bold"
                      >
                        <Edit2 size={14} />
                        <span className="text-xs">修改</span>
                      </button>
                    </div>
                  </td>
                </tr>
              ))}
              {props.tableData.length === 0 && (
                <tr>
                  <td colSpan={6} className="px-6 py-12 text-center text-sm text-gray-400">
                    当前筛选条件下暂无数据
                  </td>
                </tr>
              )}
            </tbody>
          </table>
        </div>
        <Pagination
          pageNumber={props.pageNumber}
          pageSize={props.pageSize}
          totalCount={props.totalRecordCount}
          onPageChange={props.onPageChange}
        />
      </div>
    </div>
  );
}

export default function WorkspaceApp() {
  const directoryInputRef = useRef(null);

  const [activeTab, setActiveTab] = useState('workspace');
  const [isBusy, setIsBusy] = useState(false);
  const [favoriteSearch, setFavoriteSearch] = useState('');
  const [selectedNodeId, setSelectedNodeId] = useState('');
  const [lastImportedXmindName, setLastImportedXmindName] = useState('');
  const [favoriteNodes, setFavoriteNodes] = useState([]);
  const [templateNodes, setTemplateNodes] = useState([]);
  const [previewNodes, setPreviewNodes] = useState([]);
  const [contextMenu, setContextMenu] = useState(null);

  const [dashboardFilters, setDashboardFilters] = useState(DEFAULT_DASHBOARD_FILTERS);
  const [dashboardSourceRows, setDashboardSourceRows] = useState([]);
  const [dashboardResultRows, setDashboardResultRows] = useState([]);
  const [pageNumber, setPageNumber] = useState(1);
  const [pageSize] = useState(3);
  const [totalRecordCount, setTotalRecordCount] = useState(0);

  useEffect(() => {
    let disposed = false;

    async function bootstrap() {
      setIsBusy(true);
      await new Promise((resolve) => window.setTimeout(resolve, 300));
      if (disposed) {
        return;
      }

      const initialPreviewTree = cloneTree(MOCK_WORKSPACE_TREE, { isOpen: true });
      const initialFavoriteNodes = initialPreviewTree[0]?.children
        ? [
            cloneNode(initialPreviewTree[0].children[0], { isFavorite: true }),
            cloneNode(initialPreviewTree[0].children[2], { isFavorite: true, isOpen: true }),
          ]
        : [];
      const initialTemplateNodes = cloneTree(MOCK_TEMPLATE_TREE, { isTemplate: true, isOpen: true });

      setPreviewNodes(initialPreviewTree);
      setFavoriteNodes(initialFavoriteNodes);
      setTemplateNodes(initialTemplateNodes);
      setSelectedNodeId(initialPreviewTree[0]?.id || '');

      setDashboardSourceRows(MOCK_TABLE_DATA);
      setDashboardResultRows(MOCK_TABLE_DATA);
      setTotalRecordCount(MOCK_TABLE_DATA.length);
      setIsBusy(false);
    }

    bootstrap();

    return () => {
      disposed = true;
    };
  }, []);

  function getCollectionByScope(scope) {
    if (scope === 'favorites') {
      return favoriteNodes;
    }
    if (scope === 'templates') {
      return templateNodes;
    }
    return previewNodes;
  }

  function replaceCollectionByScope(scope, nextNodes) {
    if (scope === 'favorites') {
      setFavoriteNodes(nextNodes);
      return;
    }
    if (scope === 'templates') {
      setTemplateNodes(nextNodes);
      return;
    }
    setPreviewNodes(nextNodes);
  }

  function closeContextMenu() {
    setContextMenu(null);
  }

  function handleTreeNodeClick(node, scope) {
    setSelectedNodeId(node.id);
    closeContextMenu();

    if (node.type === 'folder') {
      replaceCollectionByScope(scope, toggleOpen(getCollectionByScope(scope), node.id));
    }
  }

  function handleTreeNodeDoubleClick(node) {
    if (node.type !== 'file' || !node.file) {
      return;
    }
    const url = URL.createObjectURL(node.file);
    window.open(url, '_blank', 'noopener,noreferrer');
    window.setTimeout(() => URL.revokeObjectURL(url), 60000);
  }

  function toggleFavorite(node) {
    const exists = isNodeFavorited(node, favoriteNodes);
    if (exists) {
      const sourceIds = new Set(node.sourceIds || [node.id]);
      setFavoriteNodes((prev) =>
        prev.filter(
          (favoriteNode) =>
            !(favoriteNode.sourceIds || [favoriteNode.id]).some((sourceId) => sourceIds.has(sourceId)),
        ),
      );
      return;
    }
    setFavoriteNodes((prev) => [...prev, cloneNode(node, { isFavorite: true, isOpen: true })]);
  }

  async function handleContextMenuAction(action, node) {
    closeContextMenu();

    if (action === 'favorite') {
      toggleFavorite(node);
      return;
    }

    if (action === 'copyPath') {
      const content = node.path || node.name;
      await navigator.clipboard.writeText(content);
      return;
    }

    window.alert('浏览器原型无法直接打开系统文件位置，该能力建议在 Rust + egui 宿主中落地。');
  }

  function handleTreeNodeContextMenu(event, node, scope) {
    event.preventDefault();
    setSelectedNodeId(node.id);
    setContextMenu({
      x: event.clientX - 260,
      y: event.clientY - 110,
      node,
      scope,
    });
  }

  function handleTreeNodeDragStart(event, node, scope) {
    event.dataTransfer.effectAllowed = 'move';
    event.dataTransfer.setData(
      'application/gaotai-node',
      JSON.stringify({
        nodeId: node.id,
        scope,
      }),
    );
  }

  function handleTreeNodeDragOver(event) {
    event.preventDefault();
    event.dataTransfer.dropEffect = 'move';
  }

  function handleTreeNodeDrop(event, targetNode, targetScope) {
    event.preventDefault();
    closeContextMenu();

    const rawData = event.dataTransfer.getData('application/gaotai-node');
    if (!rawData) {
      return;
    }

    const { nodeId, scope } = JSON.parse(rawData);
    const sourceNodes = getCollectionByScope(scope);
    const draggedNode = findNodeById(sourceNodes, nodeId);
    if (!draggedNode) {
      return;
    }

    if (!targetNode) {
      replaceCollectionByScope(targetScope, [
        ...getCollectionByScope(targetScope),
        cloneNode(draggedNode, { isOpen: true, isVirtual: true }),
      ]);
      return;
    }

    if (targetNode.id === draggedNode.id && targetScope === scope) {
      return;
    }

    const groupPrefix = targetScope === 'preview' ? '画布组合' : '收藏组合';
    const virtualGroup = createVirtualGroupNode(targetNode, draggedNode, groupPrefix);
    replaceCollectionByScope(targetScope, [...getCollectionByScope(targetScope), virtualGroup]);
  }

  function handlePickLocalFolder() {
    directoryInputRef.current?.click();
  }

  function handleLocalFolderSelected(event) {
    const files = event.target.files;
    if (!files?.length) {
      return;
    }
    const nextTree = buildTreeFromFileList(files);
    setPreviewNodes(nextTree);
    setSelectedNodeId(nextTree[0]?.id || '');
    setLastImportedXmindName('');
    closeContextMenu();
    event.target.value = '';
  }

  async function handleImportXmind(file) {
    setIsBusy(true);
    await new Promise((resolve) => window.setTimeout(resolve, 300));
    setLastImportedXmindName(file.name);
    setPreviewNodes(createMockXmindTree(file.name));
    setSelectedNodeId('');
    setIsBusy(false);
  }

  async function handleGenerateFolder(treeNode) {
    const folderNodes = sanitizeFolderTree(treeNode.children || []);
    if (folderNodes.length === 0) {
      return;
    }

    if (!window.showDirectoryPicker) {
      window.alert('当前浏览器不支持目录写入，请在 Chromium 内核浏览器或 Rust + egui 宿主中执行。');
      return;
    }

    const directoryHandle = await window.showDirectoryPicker();
    await createFoldersFromTree(directoryHandle, folderNodes);
  }

  function handleSaveTemplate(treeNode) {
    const folderNodes = sanitizeFolderTree(treeNode.children || []);
    if (folderNodes.length === 0) {
      return;
    }
    const templateName = `模板-${new Date().toLocaleTimeString('zh-CN', {
      hour: '2-digit',
      minute: '2-digit',
      second: '2-digit',
    })}`;

    setTemplateNodes((prev) => [
      {
        id: createId('template'),
        name: templateName,
        type: 'folder',
        path: templateName,
        isOpen: true,
        isTemplate: true,
        children: folderNodes.map((node) => cloneNode(node, { isTemplate: true, isOpen: true })),
      },
      ...prev,
    ]);
  }

  function handleDashboardFilterChange(field, value) {
    setDashboardFilters((prev) => ({
      ...prev,
      [field]: value,
    }));
  }

  function handleDashboardSearch(filterParams) {
    const nextRows = applyDashboardFilters(dashboardSourceRows, filterParams);
    setDashboardResultRows(nextRows);
    setTotalRecordCount(nextRows.length);
    setPageNumber(1);
  }

  function handleDashboardReset() {
    setDashboardFilters(DEFAULT_DASHBOARD_FILTERS);
    setDashboardResultRows(dashboardSourceRows);
    setTotalRecordCount(dashboardSourceRows.length);
    setPageNumber(1);
  }

  function handleDashboardExport(filterParams) {
    const exportRows = applyDashboardFilters(dashboardSourceRows, filterParams);
    const header = ['ID', '年度', '区镇', '项目类别', '项目名称', '企业名称', '项目进度'];
    const content = [
      header.join(','),
      ...exportRows.map((row) =>
        [row.id, row.year, row.district, row.category, row.name, row.enterprise, row.progress]
          .map((cell) => `"${String(cell).replace(/"/g, '""')}"`)
          .join(','),
      ),
    ].join('\n');
    downloadTextFile('dashboard-export.csv', content, 'text/csv;charset=utf-8');
  }

  function handleDashboardPageChange(nextPageNumber, nextPageSize) {
    if (nextPageSize !== pageSize) {
      return;
    }
    setPageNumber(nextPageNumber);
  }

  function handleViewItem(id) {
    window.alert(`查看项目详情：${id}`);
  }

  function handleEditItem(id) {
    window.alert(`编辑项目：${id}`);
  }

  const pagedRows = dashboardResultRows.slice((pageNumber - 1) * pageSize, pageNumber * pageSize);

  return (
    <div className="min-h-screen bg-[#F3F3F3] font-sans flex flex-col overflow-hidden text-gray-900">
      <input
        ref={directoryInputRef}
        type="file"
        className="hidden"
        multiple
        webkitdirectory=""
        directory=""
        onChange={handleLocalFolderSelected}
      />

      <div className="bg-white border-b border-gray-200 flex items-center px-4 pt-2 gap-1 select-none shrink-0 shadow-sm">
        <TabButton
          icon={<FolderTree size={16} />}
          label="文件管理"
          isActive={activeTab === 'workspace'}
          onClick={() => setActiveTab('workspace')}
        />
        <TabButton
          icon={<BarChart3 size={16} />}
          label="数据看台"
          isActive={activeTab === 'dashboard'}
          onClick={() => setActiveTab('dashboard')}
        />
        <TabButton
          icon={<FileBox size={16} />}
          label="待开发页面"
          isActive={activeTab === 'todo'}
          onClick={() => setActiveTab('todo')}
        />
        <div className="flex-1"></div>

        <button className="flex items-center gap-2 px-4 py-1.5 mb-1.5 mr-2 text-gray-500 hover:text-blue-600 hover:bg-blue-50 rounded-xl transition-all group">
          <Settings size={18} className="group-hover:rotate-45 transition-transform duration-500" />
          <span className="text-sm font-bold">全局设置</span>
        </button>
      </div>

      <div className="flex-1 flex overflow-hidden p-4">
        {activeTab === 'workspace' && (
          <WorkspaceView
            favoriteNodes={favoriteNodes}
            templateNodes={templateNodes}
            previewNodes={previewNodes}
            favoriteSearch={favoriteSearch}
            selectedNodeId={selectedNodeId}
            isBusy={isBusy}
            canGenerateFolder={hasTreeContent(sanitizeFolderTree(previewNodes))}
            canSaveTemplate={hasTreeContent(previewNodes)}
            lastImportedXmindName={lastImportedXmindName}
            contextMenu={contextMenu}
            onFavoriteSearchChange={setFavoriteSearch}
            onTreeNodeClick={handleTreeNodeClick}
            onTreeNodeDoubleClick={handleTreeNodeDoubleClick}
            onTreeNodeContextMenu={handleTreeNodeContextMenu}
            onTreeNodeDragStart={handleTreeNodeDragStart}
            onTreeNodeDrop={handleTreeNodeDrop}
            onTreeNodeDragOver={handleTreeNodeDragOver}
            onPickLocalFolder={handlePickLocalFolder}
            onImportXmind={handleImportXmind}
            onGenerateFolder={handleGenerateFolder}
            onSaveTemplate={handleSaveTemplate}
            onToggleFavorite={toggleFavorite}
            onContextMenuAction={handleContextMenuAction}
            onCloseContextMenu={closeContextMenu}
          />
        )}

        {activeTab === 'dashboard' && (
          <DashboardView
            filters={dashboardFilters}
            filterOptions={DASHBOARD_FILTER_OPTIONS}
            tableData={pagedRows}
            totalRecordCount={totalRecordCount}
            pageNumber={pageNumber}
            pageSize={pageSize}
            onFilterChange={handleDashboardFilterChange}
            onSearch={handleDashboardSearch}
            onReset={handleDashboardReset}
            onExport={handleDashboardExport}
            onPageChange={handleDashboardPageChange}
            onViewItem={handleViewItem}
            onEditItem={handleEditItem}
          />
        )}

        {activeTab === 'todo' && (
          <div className="flex-1 bg-white rounded-2xl border border-gray-200 shadow-sm flex items-center justify-center text-gray-400">
            其他页面按你的节奏继续补齐，当前阶段先聚焦文件管理页。
          </div>
        )}
      </div>
    </div>
  );
}
