package com.eduinsight.ai;

public final class PromptTemplate {
    private PromptTemplate() {
    }

    public static String questionAnalysisPrompt(String paperText) {
        return """
                你是教育测评专家。请从试卷文本中识别题目，并输出合法 JSON。
                输出结构必须为：
                {
                  "questions": [
                    {
                      "questionNo": "",
                      "questionText": "",
                      "fullScore": 0,
                      "questionType": "",
                      "mainKnowledgePoint": "",
                      "secondaryKnowledgePoints": [],
                      "abilityDimensions": [],
                      "difficulty": "简单|中等|较难|困难",
                      "confidence": 0.0,
                      "reason": ""
                    }
                  ]
                }
                约束：
                1. 不能编造题目。
                2. 不能改变原题含义。
                3. 如果题号或分值无法判断，标记为 null 或待确认。
                4. 题型要稳定，不要自由生成过多同义词。
                5. 主知识点必须唯一。
                6. 输出必须是合法 JSON。
                7. 不要输出 Markdown。
                8. 不要输出解释性废话。

                试卷文本：
                """ + paperText;
    }

    public static String reportPrompt(String analysisJson) {
        return """
                请基于系统计算结果生成教师可复制的学生学情报告。
                报告必须包括：总体表现、优势题型、薄弱题型、薄弱知识点、可能原因、学习建议、教师关注建议。
                不得虚构分数、排名、课堂表现或学生性格。只能使用给定 JSON 中的数据。
                输出 Markdown 正文，不要输出额外解释。

                系统计算结果：
                """ + analysisJson;
    }
}
