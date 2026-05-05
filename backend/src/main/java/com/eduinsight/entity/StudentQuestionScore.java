package com.eduinsight.entity;

import com.baomidou.mybatisplus.annotation.IdType;
import com.baomidou.mybatisplus.annotation.TableId;
import com.baomidou.mybatisplus.annotation.TableName;
import lombok.Data;

import java.math.BigDecimal;
import java.time.LocalDateTime;

@Data
@TableName("student_question_score")
public class StudentQuestionScore {
    @TableId(type = IdType.AUTO)
    private Long id;
    private Long studentId;
    private Long examId;
    private Long questionId;
    private BigDecimal score;
    private BigDecimal fullScore;
    private LocalDateTime createdAt;
    private LocalDateTime updatedAt;
}
