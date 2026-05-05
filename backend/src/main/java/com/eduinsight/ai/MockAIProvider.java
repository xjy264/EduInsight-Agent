package com.eduinsight.ai;

import org.springframework.stereotype.Component;

import java.math.BigDecimal;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

@Component
public class MockAIProvider implements AIProvider {
    private static final Pattern QUESTION_START = Pattern.compile("^(?:第)?([0-9一二三四五六七八九十]+)[.、．)]\\s*(.*)$");
    private static final Pattern SCORE = Pattern.compile("([0-9]+(?:\\.[0-9]+)?)\\s*分");

    @Override
    public AiQuestionAnalysisResponse analyzeQuestions(String text) {
        AiQuestionAnalysisResponse response = new AiQuestionAnalysisResponse();
        List<String> blocks = splitQuestions(text);
        int index = 1;
        for (String block : blocks) {
            ParsedQuestion question = buildQuestion(index, block);
            response.getQuestions().add(question);
            index++;
        }
        if (response.getQuestions().isEmpty() && text != null && !text.isBlank()) {
            response.getQuestions().add(buildQuestion(1, text.trim()));
        }
        return response;
    }

    @Override
    public String generateStudentReport(String analysisJson) {
        return """
                # 学生学情分析报告

                ## 总体表现
                本报告由 MockAIProvider 基于系统计算结果生成，可用于本地演示。请教师结合逐题得分、题型得分率和知识点得分率进行复核。

                ## 优势题型
                优先关注分析结果中得分率较高的题型，作为后续巩固训练的基础。

                ## 薄弱题型
                请重点查看系统识别的薄弱题型 Top 3，并结合原题检查失分原因。

                ## 薄弱知识点
                请围绕薄弱知识点安排错题归因、同类题训练和课堂追踪。

                ## 可能原因
                可能与概念理解不稳、数量关系提取不足、计算过程不规范或综合题审题不完整有关。以上判断仅基于得分与标签，不涉及课堂表现或学生性格。

                ## 学习建议
                建议按“错题复盘 -> 同类变式 -> 限时训练 -> 再测反馈”的顺序推进。

                ## 教师关注建议
                建议教师优先关注低于学生总得分率的题型和知识点，并对样本较少的维度谨慎下结论。
                """;
    }

    private List<String> splitQuestions(String text) {
        List<String> blocks = new ArrayList<>();
        if (text == null || text.isBlank()) {
            return blocks;
        }
        StringBuilder current = new StringBuilder();
        for (String line : text.split("\\R")) {
            String trimmed = line.trim();
            if (trimmed.isBlank()) {
                continue;
            }
            if (QUESTION_START.matcher(trimmed).find() && !current.isEmpty()) {
                blocks.add(current.toString().trim());
                current.setLength(0);
            }
            current.append(trimmed).append('\n');
        }
        if (!current.isEmpty()) {
            blocks.add(current.toString().trim());
        }
        return blocks;
    }

    private ParsedQuestion buildQuestion(int index, String block) {
        ParsedQuestion question = new ParsedQuestion();
        Matcher noMatcher = QUESTION_START.matcher(block);
        String questionText = block;
        if (noMatcher.find()) {
            question.setQuestionNo(noMatcher.group(1));
            questionText = noMatcher.group(2).isBlank() ? block : noMatcher.group(2);
        } else {
            question.setQuestionNo(String.valueOf(index));
        }
        question.setQuestionText(questionText.trim());
        question.setFullScore(extractScore(block));
        applyHeuristicTags(question);
        question.setConfidence(new BigDecimal("0.82"));
        question.setReason("MockAIProvider 根据题干关键词生成演示标签，需教师复核确认。");
        return question;
    }

    private BigDecimal extractScore(String block) {
        Matcher matcher = SCORE.matcher(block);
        if (matcher.find()) {
            return new BigDecimal(matcher.group(1));
        }
        return new BigDecimal("10");
    }

    private void applyHeuristicTags(ParsedQuestion question) {
        String text = question.getQuestionText();
        if (text.contains("函数")) {
            question.setQuestionType("填空题");
            question.setMainKnowledgePoint("函数基础");
            question.setSecondaryKnowledgePoints(List.of("函数值", "变量关系"));
            question.setAbilityDimensions(List.of("模型理解", "运算能力"));
            question.setDifficulty("中等");
        } else if (text.contains("方程") || text.contains("不等式")) {
            question.setQuestionType("解答题");
            question.setMainKnowledgePoint(text.contains("不等式") ? "一元一次不等式" : "方程求解");
            question.setSecondaryKnowledgePoints(List.of("等式性质", "代数运算"));
            question.setAbilityDimensions(List.of("运算能力", "推理能力"));
            question.setDifficulty("中等");
        } else if (text.contains("平均数") || text.contains("中位数") || text.contains("统计")) {
            question.setQuestionType("简答题");
            question.setMainKnowledgePoint("数据统计");
            question.setSecondaryKnowledgePoints(List.of("统计量含义"));
            question.setAbilityDimensions(List.of("数据分析", "表达能力"));
            question.setDifficulty("中等");
        } else if (text.contains("折") || text.contains("原价") || text.contains("实际")) {
            question.setQuestionType("应用题");
            question.setMainKnowledgePoint("实际问题建模");
            question.setSecondaryKnowledgePoints(List.of("数量关系"));
            question.setAbilityDimensions(List.of("建模能力", "运算能力"));
            question.setDifficulty("中等");
        } else if (text.contains("三角形") || text.contains("矩形") || text.contains("面积")) {
            question.setQuestionType("解答题");
            question.setMainKnowledgePoint("几何图形");
            question.setSecondaryKnowledgePoints(List.of("角度计算", "面积计算"));
            question.setAbilityDimensions(List.of("空间观念", "推理能力"));
            question.setDifficulty("中等");
        } else {
            question.setQuestionType("计算题");
            question.setMainKnowledgePoint("基础运算");
            question.setSecondaryKnowledgePoints(List.of("数与式"));
            question.setAbilityDimensions(List.of("运算能力"));
            question.setDifficulty("简单");
        }
    }
}
